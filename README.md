# GC Launcher — Rust + Slint

Reimplementação independente da interface do Content Manager para Assetto Corsa.

## Estado atual

- Base original do Content Manager preservada na branch `main`.
- Esta branch contém somente o novo projeto Rust + Slint.
- Primeira etapa: estrutura visual e navegação demonstrativa.
- Integrações reais com Assetto Corsa serão implementadas depois da conclusão da interface.

## Desenvolvimento

Requisitos para desenvolvimento: Rust stable e toolchain do sistema operacional.

```bash
cargo run
```

## Arquitetura

- `src/`: lógica Rust e estado da aplicação.
- `ui/`: interface declarativa Slint.
- `assets/`: recursos visuais próprios/selecionados para a implementação.

A interface inicial usa resolução lógica de 1600 × 739 e renderer software como base de compatibilidade.

## Validação

O workflow GitHub Actions compila o executável Windows em modo release a cada alteração no código da aplicação.
