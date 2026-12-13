//! Contrato entre back e front: DTOs de entrada e saída da API.
//!
//! Os tipos TypeScript do Next.js são gerados daqui (ts-rs) a cada build, então
//! uma mudança que quebre o front falha no CI. O mesmo contrato vale para a
//! nuvem e para um nó próprio: o app só muda o endereço do servidor.
//! Licença MIT OR Apache-2.0; por isso não depende do `shared-kernel` (AGPL).

pub mod v1;
