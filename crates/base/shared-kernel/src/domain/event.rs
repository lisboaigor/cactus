//! Evento de domínio e envelope padrão.
//!
//! O payload é o fato de negócio (no passado: `CaixaAberto`). O envelope leva
//! o que todo evento precisa para auditoria, idempotência e replicação. Os
//! campos da cadeia do nó (sequência, hash anterior, assinatura) são
//! acrescentados pelo `mandacaru-eventstore` ao gravar, não pelo domínio.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use super::{
    aggregate::Version,
    ids::{DeviceId, EstabelecimentoId, NodeId, TenantId, UserId},
};

/// Um fato que aconteceu num agregado.
///
/// O nome é estável e gravado no log: trocar o nome de um tipo Rust não pode
/// mudar `event_type`. Mudanças no formato sobem `schema_version` e ganham um
/// upcaster.
pub trait DomainEvent: Serialize + DeserializeOwned + Clone + Send + Sync + 'static {
    /// Nome estável do evento, como `"pdv.CaixaAberto"`.
    fn event_type(&self) -> &'static str;

    /// Versão do esquema do payload.
    fn schema_version(&self) -> u16 {
        1
    }
}

crate::typed_id!(
    /// Id único de um evento gravado; também serve de id de mensagem no inbox.
    EventId
);

/// Quem causou o evento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "id", rename_all = "snake_case")]
pub enum Actor {
    /// Um usuário autenticado.
    User(UserId),
    /// Um dispositivo registrado, como um caixa.
    Device(DeviceId),
    /// Uma política ou job do próprio sistema, pelo nome.
    System(String),
    /// Outro nó, ao replicar ou encaminhar.
    Node(NodeId),
}

/// Em nome de quem o ator agiu, quando não foi em nome próprio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnBehalfOf {
    /// Delegação assinada pelo cliente a outro tenant (contador, escritório).
    Delegation {
        /// Tenant que recebeu a delegação.
        delegate: TenantId,
    },
    /// Elevação de suporte, com a finalidade declarada.
    Elevation {
        /// Finalidade, de uma lista fechada no `mandacaru-tenancy`.
        purpose: String,
    },
}

/// De onde veio o fato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    /// Pedido feito com o nó alcançável.
    #[default]
    Online,
    /// Venda ou operação feita no caixa sem rede.
    PdvOffline,
    /// Importação de dados.
    Import,
    /// Política ou job do sistema.
    Job,
}

/// Metadados comuns a todo evento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventMetadata {
    /// Tenant dono do dado.
    pub tenant: TenantId,
    /// Estabelecimento, quando o fato é de um.
    pub estabelecimento: Option<EstabelecimentoId>,
    /// Quem causou.
    pub actor: Actor,
    /// Delegação ou elevação usada, quando houver.
    pub on_behalf_of: Option<OnBehalfOf>,
    /// De onde veio o fato.
    pub origin: Origin,
    /// Agrupa tudo o que nasceu do mesmo pedido.
    pub correlation_id: Uuid,
    /// O evento ou comando que causou este, quando houver.
    pub causation_id: Option<Uuid>,
    /// Quando o fato aconteceu (no caixa offline, a hora do caixa).
    pub occurred_at: DateTime<Utc>,
}

/// Um evento com o seu agregado, versão e metadados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "E: DomainEvent")]
pub struct EventEnvelope<E: DomainEvent> {
    /// Id do evento.
    pub event_id: EventId,
    /// Tipo do agregado, como `"pdv.Caixa"`.
    pub aggregate_type: String,
    /// Id do agregado.
    pub aggregate_id: Uuid,
    /// Versão do agregado depois deste evento.
    pub version: Version,
    /// O fato.
    pub payload: E,
    /// Metadados.
    pub metadata: EventMetadata,
}
