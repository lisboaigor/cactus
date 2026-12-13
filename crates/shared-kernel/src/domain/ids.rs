//! Identificadores tipados.
//!
//! Todos os ids de entidade são UUID v7, gerados pela aplicação e nunca por
//! sequência do banco, para que um tenant possa mudar de célula sem renumerar
//! nada. `NodeId` é diferente: é a chave pública Ed25519 do nó.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

/// Declara um id tipado sobre `Uuid`.
///
/// Cada id é um tipo próprio, então um `TenantId` nunca é aceito onde se
/// espera um `UserId`.
#[macro_export]
macro_rules! typed_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name($crate::__private::uuid::Uuid);

        impl $crate::__private::serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error>
            where
                S: $crate::__private::serde::Serializer,
            {
                $crate::__private::serde::Serialize::serialize(&self.0, serializer)
            }
        }

        impl<'de> $crate::__private::serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
            where
                D: $crate::__private::serde::Deserializer<'de>,
            {
                <$crate::__private::uuid::Uuid as $crate::__private::serde::Deserialize>::deserialize(deserializer)
                    .map(Self)
            }
        }

        impl $name {
            /// Gera um id novo (UUID v7, ordenável pelo tempo).
            #[must_use]
            pub fn new() -> Self {
                Self($crate::__private::uuid::Uuid::now_v7())
            }

            /// Envolve um UUID existente, por exemplo lido do banco.
            #[must_use]
            pub const fn from_uuid(uuid: $crate::__private::uuid::Uuid) -> Self {
                Self(uuid)
            }

            /// O UUID por trás do id.
            #[must_use]
            pub const fn as_uuid(&self) -> $crate::__private::uuid::Uuid {
                self.0
            }
        }

        impl ::std::default::Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::__private::uuid::Error;

            fn from_str(s: &str) -> ::std::result::Result<Self, Self::Err> {
                $crate::__private::uuid::Uuid::parse_str(s).map(Self)
            }
        }

        impl ::std::convert::From<$name> for $crate::__private::uuid::Uuid {
            fn from(id: $name) -> Self {
                id.0
            }
        }
    };
}

typed_id!(
    /// Tenant: a empresa, o grupo ou o escritório contábil.
    TenantId
);
typed_id!(
    /// Estabelecimento do tenant (um CNPJ, com suas séries, estoque e caixas).
    EstabelecimentoId
);
typed_id!(
    /// Usuário da plataforma.
    UserId
);
typed_id!(
    /// Dispositivo registrado (caixa, terminal) que age sem usuário.
    DeviceId
);
typed_id!(
    /// Célula da nuvem (nós de aplicação com Postgres e Redis próprios).
    CellId
);

/// Id de um nó: a chave pública Ed25519 de 32 bytes.
///
/// Mostrado e lido em hexadecimal minúsculo.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct NodeId([u8; 32]);

impl NodeId {
    /// Envolve os bytes da chave pública.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Os bytes da chave pública.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeId({self})")
    }
}

/// Texto que não é um `NodeId` em hexadecimal.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("NodeId inválido: esperados 64 dígitos hexadecimais")]
pub struct InvalidNodeId;

impl FromStr for NodeId {
    type Err = InvalidNodeId;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.as_bytes();
        if s.len() != 64 {
            return Err(InvalidNodeId);
        }
        let mut bytes = [0u8; 32];
        for (i, pair) in s.as_chunks::<2>().0.iter().enumerate() {
            let hi = hex_value(pair[0]).ok_or(InvalidNodeId)?;
            let lo = hex_value(pair[1]).ok_or(InvalidNodeId)?;
            bytes[i] = (hi << 4) | lo;
        }
        Ok(Self(bytes))
    }
}

fn hex_value(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_ids_are_v7_and_round_trip_as_text() {
        let id = TenantId::new();
        assert_eq!(id.as_uuid().get_version_num(), 7);
        assert_eq!(id.to_string().parse::<TenantId>(), Ok(id));
    }

    #[test]
    fn node_id_in_hexadecimal() {
        let id = NodeId::from_bytes([0xab; 32]);
        let text = id.to_string();
        assert_eq!(text.len(), 64);
        assert_eq!(text.parse::<NodeId>(), Ok(id));
        assert_eq!("xyz".parse::<NodeId>(), Err(InvalidNodeId));
    }
}
