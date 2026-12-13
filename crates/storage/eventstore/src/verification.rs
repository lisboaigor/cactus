//! Verificação ao receber eventos de outro nó.
//!
//! Confere, nesta ordem: o autor da cadeia, a sequência sem lacunas, o hash
//! anterior, o hash do próprio evento e a assinatura. O que falhar é recusado
//! e gera alerta. Que o autor seja o dono do agregado é conferido à parte,
//! com [`ensure_owner`], porque depende da tabela `aggregate_owners`.

use mandacaru_node::verify as verify_signature;
use shared_kernel::{NodeId, TenantId};

use crate::chain::{ChainHead, SealedEvent, hash_event};

/// Por que um evento recebido foi recusado.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VerifyError {
    /// O evento é de outro nó, não da cadeia esperada.
    #[error("evento do nó {got}, esperado {expected}")]
    WrongChain {
        /// Nó da cadeia.
        expected: NodeId,
        /// Autor do evento.
        got: NodeId,
    },
    /// O evento é de outro tenant.
    #[error("evento de outro tenant na cadeia do tenant {expected}")]
    WrongTenant {
        /// Tenant da cadeia.
        expected: TenantId,
    },
    /// Sequência fora de ordem ou com lacuna.
    #[error("sequência {got}, esperada {expected}")]
    Gap {
        /// Próxima sequência esperada.
        expected: u64,
        /// Sequência recebida.
        got: u64,
    },
    /// O hash anterior não é o do último evento conhecido do nó.
    #[error("hash anterior não confere")]
    BrokenLink,
    /// O hash não corresponde ao conteúdo: o evento foi alterado.
    #[error("hash não confere com o conteúdo")]
    Tampered,
    /// A assinatura não é do autor.
    #[error("assinatura inválida")]
    BadSignature,
    /// O autor não é o dono do agregado.
    #[error("o nó {author} não é dono do agregado (dono: {owner})")]
    NotOwner {
        /// Autor do evento.
        author: NodeId,
        /// Dono registrado.
        owner: NodeId,
    },
}

/// Verifica o próximo evento de uma cadeia e devolve a nova cabeça.
///
/// # Errors
///
/// O primeiro problema encontrado.
pub fn verify_next(head: ChainHead, sealed: &SealedEvent) -> Result<ChainHead, VerifyError> {
    let event = &sealed.event;
    if event.author != head.node {
        return Err(VerifyError::WrongChain {
            expected: head.node,
            got: event.author,
        });
    }
    if event.stream.tenant != head.tenant || event.metadata.tenant != head.tenant {
        return Err(VerifyError::WrongTenant {
            expected: head.tenant,
        });
    }
    let expected = head.sequence + 1;
    if event.node_sequence != expected {
        return Err(VerifyError::Gap {
            expected,
            got: event.node_sequence,
        });
    }
    if sealed.prev_hash != head.hash {
        return Err(VerifyError::BrokenLink);
    }
    let hash = hash_event(event, sealed.prev_hash);
    if hash != sealed.hash {
        return Err(VerifyError::Tampered);
    }
    verify_signature(&event.author, &hash.0, &sealed.signature)
        .map_err(|_| VerifyError::BadSignature)?;
    Ok(ChainHead {
        tenant: head.tenant,
        node: head.node,
        sequence: expected,
        hash,
    })
}

/// Verifica uma sequência de eventos do mesmo nó a partir de uma cabeça.
///
/// # Errors
///
/// O primeiro evento recusado, com a sua posição no lote.
pub fn verify_chain<'a>(
    head: ChainHead,
    events: impl IntoIterator<Item = &'a SealedEvent>,
) -> Result<ChainHead, (usize, VerifyError)> {
    events
        .into_iter()
        .enumerate()
        .try_fold(head, |head, (i, sealed)| {
            verify_next(head, sealed).map_err(|e| (i, e))
        })
}

/// Confere que o autor do evento é o dono do agregado. Um agregado sem dono
/// registrado é aceito: o primeiro autor passa a ser o dono.
///
/// # Errors
///
/// [`VerifyError::NotOwner`] quando outro nó é o dono.
pub fn ensure_owner(sealed: &SealedEvent, owner: Option<NodeId>) -> Result<(), VerifyError> {
    match owner {
        Some(owner) if owner != sealed.event.author => Err(VerifyError::NotOwner {
            author: sealed.event.author,
            owner,
        }),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use mandacaru_node::NodeIdentity;
    use shared_kernel::{
        Actor, EventId, EventMetadata, NewEvent, Origin, StreamId, TenantId, Version,
    };

    use super::*;
    use crate::chain::seal;

    fn new_event(tenant: TenantId, n: u8) -> NewEvent {
        NewEvent {
            event_id: EventId::new(),
            event_type: "test.Happened".into(),
            schema_version: 1,
            payload: format!(r#"{{"n":{n}}}"#).into_bytes(),
            metadata: EventMetadata {
                tenant,
                estabelecimento: None,
                actor: Actor::System("test".into()),
                on_behalf_of: None,
                origin: Origin::Online,
                correlation_id: EventId::new().as_uuid(),
                causation_id: None,
                occurred_at: Utc::now(),
            },
        }
    }

    fn chain_of(identity: &NodeIdentity, n: u8) -> Vec<SealedEvent> {
        let tenant = TenantId::new();
        let stream = StreamId {
            tenant,
            aggregate_type: "test.Aggregate".into(),
            aggregate_id: EventId::new().as_uuid(),
        };
        let mut head = ChainHead::genesis(tenant, identity.node_id());
        (1..=n)
            .map(|i| {
                let (sealed, next) = seal(
                    identity,
                    head,
                    stream.clone(),
                    Version(u64::from(i)),
                    new_event(tenant, i),
                    Utc::now(),
                );
                head = next;
                sealed
            })
            .collect()
    }

    fn genesis_of(events: &[SealedEvent]) -> ChainHead {
        let first = &events[0].event;
        ChainHead::genesis(first.stream.tenant, first.author)
    }

    #[test]
    fn intact_chain_verifies() {
        let identity = NodeIdentity::from_seed([7; 32]);
        let events = chain_of(&identity, 3);
        let head = verify_chain(genesis_of(&events), &events).unwrap();
        assert_eq!(head.sequence, 3);
        assert_eq!(head.hash, events[2].hash);
    }

    #[test]
    fn tampered_payload_is_detected() {
        let identity = NodeIdentity::from_seed([7; 32]);
        let mut events = chain_of(&identity, 2);
        events[1].event.payload = br#"{"n":99}"#.to_vec();
        let err = verify_chain(genesis_of(&events), &events).unwrap_err();
        assert_eq!(err, (1, VerifyError::Tampered));
    }

    #[test]
    fn deleted_event_leaves_a_gap() {
        let identity = NodeIdentity::from_seed([7; 32]);
        let mut events = chain_of(&identity, 3);
        events.remove(1);
        let err = verify_chain(genesis_of(&events), &events).unwrap_err();
        assert_eq!(
            err,
            (
                1,
                VerifyError::Gap {
                    expected: 2,
                    got: 3
                }
            )
        );
    }

    #[test]
    fn foreign_signature_is_rejected() {
        let identity = NodeIdentity::from_seed([7; 32]);
        let impostor = NodeIdentity::from_seed([8; 32]);
        let mut events = chain_of(&identity, 1);
        events[0].signature = impostor.sign(&events[0].hash.0);
        let err = verify_chain(genesis_of(&events), &events).unwrap_err();
        assert_eq!(err, (0, VerifyError::BadSignature));
    }

    #[test]
    fn other_tenant_event_is_rejected() {
        let identity = NodeIdentity::from_seed([7; 32]);
        let events = chain_of(&identity, 1);
        let head = ChainHead::genesis(TenantId::new(), identity.node_id());
        assert!(matches!(
            verify_next(head, &events[0]),
            Err(VerifyError::WrongTenant { .. })
        ));
    }

    #[test]
    fn author_must_be_the_owner() {
        let identity = NodeIdentity::from_seed([7; 32]);
        let events = chain_of(&identity, 1);
        let other = NodeIdentity::from_seed([9; 32]).node_id();
        assert!(ensure_owner(&events[0], None).is_ok());
        assert!(ensure_owner(&events[0], Some(identity.node_id())).is_ok());
        assert!(matches!(
            ensure_owner(&events[0], Some(other)),
            Err(VerifyError::NotOwner { .. })
        ));
    }
}
