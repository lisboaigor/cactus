//! Paginação de consultas.

use serde::{Deserialize, Serialize};

/// Maior página aceita.
pub const MAX_PAGE_SIZE: u32 = 100;

/// Pedido de página: número a partir de 1 e tamanho entre 1 e [`MAX_PAGE_SIZE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRequest {
    page: u32,
    size: u32,
}

impl PageRequest {
    /// Ajusta valores fora do intervalo em vez de falhar.
    #[must_use]
    pub fn new(page: u32, size: u32) -> Self {
        Self {
            page: page.max(1),
            size: size.clamp(1, MAX_PAGE_SIZE),
        }
    }

    /// Número da página (a partir de 1).
    #[must_use]
    pub const fn page(&self) -> u32 {
        self.page
    }

    /// Tamanho da página.
    #[must_use]
    pub const fn size(&self) -> u32 {
        self.size
    }

    /// Itens a pular.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        (self.page as u64 - 1) * self.size as u64
    }
}

impl Default for PageRequest {
    fn default() -> Self {
        Self::new(1, 20)
    }
}

/// Uma página de resultados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page<T> {
    /// Itens da página.
    pub items: Vec<T>,
    /// Total de itens em todas as páginas.
    pub total: u64,
    /// Página pedida.
    pub request: PageRequest,
}

impl<T> Page<T> {
    /// Número de páginas.
    #[must_use]
    pub fn pages(&self) -> u64 {
        self.total.div_ceil(u64::from(self.request.size()))
    }

    /// Converte os itens mantendo a paginação.
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            total: self.total,
            request: self.request,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_limits_and_computes_offset() {
        let request = PageRequest::new(0, 500);
        assert_eq!((request.page(), request.size()), (1, MAX_PAGE_SIZE));
        assert_eq!(PageRequest::new(3, 20).offset(), 40);
        let page = Page {
            items: vec![1],
            total: 41,
            request: PageRequest::new(1, 20),
        };
        assert_eq!(page.pages(), 3);
    }
}
