//! A cadeia de eventos de um nó para um tenant.
//!
//! Há uma cadeia por par (tenant, nó): numa célula da nuvem o mesmo nó grava
//! para muitos tenants, e o log de cada um precisa sair sozinho (exportação,
//! mudança de plano, RLS) sem deixar lacunas na sequência.
//!
//! Todo evento que um nó grava leva a sequência do nó, o hash do evento
//! anterior dele e a assinatura da sua chave. Alterar ou apagar um evento
//! antigo quebra a cadeia, e qualquer nó que receber o log percebe.
//!
//! O hash é BLAKE3 sobre uma codificação canônica do evento (campos com
//! tamanho prefixado, em ordem fixa), e inclui os bytes do payload como foram
//! gravados: se o payload tem dado pessoal cifrado, o hash é sobre o texto
//! cifrado, e a cadeia continua verificável depois do descarte da chave (LGPD).
//!
//! Tudo aqui são funções puras sobre dados: [`seal`] produz o evento selado e
//! a nova cabeça da cadeia; quem guarda a cabeça é o adaptador do store.

use chrono::{DateTime, Utc};
use mandacaru_node::{NodeIdentity, NodeSignature};
use shared_kernel::{
    Actor, EventMetadata, NewEvent, NodeId, OnBehalfOf, Origin, RecordedEvent, StreamId, TenantId,
    Version,
};

/// Prefixo de domínio do hash, versionado com o formato.
const DOMAIN: &[u8] = b"mandacaru.event.v1";

/// Hash BLAKE3 de 32 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChainHash(pub [u8; 32]);

impl ChainHash {
    /// O "anterior" do primeiro evento de um nó.
    pub const GENESIS: Self = Self([0; 32]);
}

/// Onde a cadeia de um nó está: último número e último hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainHead {
    /// Tenant dono da cadeia.
    pub tenant: TenantId,
    /// Nó que escreve a cadeia.
    pub node: NodeId,
    /// Sequência do último evento (0 antes do primeiro).
    pub sequence: u64,
    /// Hash do último evento ([`ChainHash::GENESIS`] antes do primeiro).
    pub hash: ChainHash,
}

impl ChainHead {
    /// Cadeia vazia de um nó para um tenant.
    #[must_use]
    pub const fn genesis(tenant: TenantId, node: NodeId) -> Self {
        Self {
            tenant,
            node,
            sequence: 0,
            hash: ChainHash::GENESIS,
        }
    }
}

/// Um evento gravado com os campos da cadeia.
#[derive(Debug, Clone, PartialEq)]
pub struct SealedEvent {
    /// O evento, com autor e sequência.
    pub event: RecordedEvent,
    /// Hash do evento anterior do mesmo nó.
    pub prev_hash: ChainHash,
    /// Hash deste evento.
    pub hash: ChainHash,
    /// Assinatura do autor sobre `hash`.
    pub signature: NodeSignature,
}

/// Sela um evento novo na cadeia do nó.
///
/// Devolve o evento selado e a cabeça seguinte. A cabeça precisa ser a do
/// nó da identidade e a do tenant do fluxo.
#[must_use]
pub fn seal(
    identity: &NodeIdentity,
    head: ChainHead,
    stream: StreamId,
    version: Version,
    event: NewEvent,
    recorded_at: DateTime<Utc>,
) -> (SealedEvent, ChainHead) {
    let recorded = RecordedEvent {
        stream,
        version,
        event_id: event.event_id,
        event_type: event.event_type,
        schema_version: event.schema_version,
        payload: event.payload,
        metadata: event.metadata,
        author: identity.node_id(),
        node_sequence: head.sequence + 1,
        recorded_at,
    };
    let hash = hash_event(&recorded, head.hash);
    let signature = identity.sign(&hash.0);
    let next = ChainHead {
        tenant: head.tenant,
        node: recorded.author,
        sequence: recorded.node_sequence,
        hash,
    };
    (
        SealedEvent {
            event: recorded,
            prev_hash: head.hash,
            hash,
            signature,
        },
        next,
    )
}

/// Hash canônico de um evento, encadeado ao anterior.
#[must_use]
pub fn hash_event(event: &RecordedEvent, prev_hash: ChainHash) -> ChainHash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(DOMAIN);
    field(&mut hasher, event.stream.tenant.as_uuid().as_bytes());
    field(&mut hasher, event.stream.aggregate_type.as_bytes());
    field(&mut hasher, event.stream.aggregate_id.as_bytes());
    hasher.update(&event.version.0.to_be_bytes());
    field(&mut hasher, event.event_id.as_uuid().as_bytes());
    field(&mut hasher, event.event_type.as_bytes());
    hasher.update(&event.schema_version.to_be_bytes());
    metadata(&mut hasher, &event.metadata);
    field(&mut hasher, &event.payload);
    hasher.update(event.author.as_bytes());
    hasher.update(&event.node_sequence.to_be_bytes());
    hasher.update(&event.recorded_at.timestamp_micros().to_be_bytes());
    hasher.update(&prev_hash.0);
    ChainHash(*hasher.finalize().as_bytes())
}

/// Metadados campo a campo, em ordem fixa.
fn metadata(hasher: &mut blake3::Hasher, m: &EventMetadata) {
    field(hasher, m.tenant.as_uuid().as_bytes());
    match m.estabelecimento {
        Some(id) => field(hasher, id.as_uuid().as_bytes()),
        None => field(hasher, &[]),
    }
    match &m.actor {
        Actor::User(id) => {
            hasher.update(&[1]);
            field(hasher, id.as_uuid().as_bytes());
        }
        Actor::Device(id) => {
            hasher.update(&[4]);
            field(hasher, id.as_uuid().as_bytes());
        }
        Actor::System(name) => {
            hasher.update(&[2]);
            field(hasher, name.as_bytes());
        }
        Actor::Node(node) => {
            hasher.update(&[3]);
            field(hasher, node.as_bytes());
        }
    }
    match &m.on_behalf_of {
        None => {
            hasher.update(&[0]);
        }
        Some(OnBehalfOf::Delegation { delegate }) => {
            hasher.update(&[1]);
            field(hasher, delegate.as_uuid().as_bytes());
        }
        Some(OnBehalfOf::Elevation { purpose }) => {
            hasher.update(&[2]);
            field(hasher, purpose.as_bytes());
        }
    }
    hasher.update(&[match m.origin {
        Origin::Online => 1,
        Origin::PdvOffline => 2,
        Origin::Import => 3,
        Origin::Job => 4,
    }]);
    field(hasher, m.correlation_id.as_bytes());
    match m.causation_id {
        Some(id) => field(hasher, id.as_bytes()),
        None => field(hasher, &[]),
    }
    hasher.update(&m.occurred_at.timestamp_micros().to_be_bytes());
}

/// Campo de tamanho variável: tamanho em 8 bytes e depois o conteúdo.
fn field(hasher: &mut blake3::Hasher, bytes: &[u8]) {
    hasher.update(&(bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
}
