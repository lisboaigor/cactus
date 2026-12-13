//! Agregado Endereço de recebimento.
//!
//! Carteira, rede, índice de derivação ou invoice, cobrança vinculada, data. Invariante de uso único: vinculado a uma cobrança, nunca volta a ser oferecido, mesmo que ela expire; pagamento em endereço já usado é registrado e sinalizado, nunca atribuído a outra cobrança.
//!
//! A pôr aqui: id, estado, eventos, `apply` e as invariantes do doc de regras.
