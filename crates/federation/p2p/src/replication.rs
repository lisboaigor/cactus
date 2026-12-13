//! Replicação por cursor: cada nó pede ao outro os eventos depois do último
//! cursor e reaplica as projeções. Com um escritor por agregado, juntar logs
//! nunca gera conflito; a ordem entre nós vem da causalidade e, sem ela, da data.
