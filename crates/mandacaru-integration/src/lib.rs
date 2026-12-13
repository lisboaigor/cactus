//! Linguagem publicada (DDD): os eventos de integração trocados entre módulos.
//!
//! Um módulo nunca importa o domínio de outro nem chama seus handlers. Ele
//! publica aqui o que os outros podem saber e assina o que precisa, pelo
//! outbox e pela fila. Se o módulo consumidor está desligado no tenant, o
//! evento simplesmente não tem assinante.
//!
//! O mesmo envelope serve à federação entre nós, por isso é um protocolo
//! estável e publicado sob MIT OR Apache-2.0.
//! Por isso não depende do `shared-kernel` (AGPL): define os próprios tipos de fio.

pub mod carteiras;
pub mod catalogo;
pub mod clientes;
pub mod compras;
pub mod envelope;
pub mod estoque;
pub mod financeiro;
pub mod fiscal;
pub mod mandacaru_pay;
pub mod painel;
pub mod pdv;
pub mod plataforma;
pub mod relatorios;
pub mod vendas;
