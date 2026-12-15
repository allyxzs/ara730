//! ARA 730 · Chaos Testing — quebre de propósito, com cordão de isolamento.
//!
//! Plano de chaos em texto, travas de segurança (rollback obrigatório,
//! raio de impacto ≤ 50%) e simulação determinística local de latência,
//! erros, disponibilidade e queima do orçamento de erro. Só stdlib:
//! nenhuma crate externa, nenhuma rede (o servidor escuta só em 127.0.0.1).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
