# Regras para Agentes de IA — Fork Exabit (`RustDeskExabit`)

Este repositório é um fork do projeto oficial [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) (`upstream`).
O objetivo deste documento é garantir que **toda customização feita fora do projeto original** seja facilmente identificável durante futuros merges (`git fetch upstream && git merge upstream/master`).

## 1. Padrão Obrigatório de Anotação no Código

Toda alteração, adição ou remoção feita fora do código original do RustDesk **DEVE** ser delimitada por marcadores padronizados com um resumo curto do motivo:

- **Rust (`.rs`) e Dart (`.dart`) / C++ (`.cpp`, `.h`):**
  ```dart
  // [EXABIT-START] Motivo resumido da alteração
  ...código customizado...
  // [EXABIT-END]
  ```
- **Python (`.py`), TOML (`.toml`), YAML (`.yml`), Shell/PowerShell (`.sh`, `.ps1`):**
  ```toml
  # [EXABIT-START] Motivo resumido da alteração
  ...configuração customizada...
  # [EXABIT-END]
  ```

Quando um bloco original do `upstream` for **desativado ou removido**, mantenha um comentário `// [EXABIT-START] Disabled: <motivo> ... // [EXABIT-END]` no local para sinalizar claramente a intenção durante conflitos de merge.

## 2. Registro Obrigatório no Changelog

- Sempre que adicionar, alterar ou remover qualquer funcionalidade/customização da Exabit, atualize o arquivo [`EXABIT_CHANGELOG.md`](EXABIT_CHANGELOG.md) na raiz do repositório, informando:
  - Categoria da mudança (`[Exabit Branding]`, `[Client-Only]`, etc.)
  - Arquivos afetados
  - Comportamento implementado

## 3. Regras de Arquitetura e Submódulos

- **Não altere o submódulo `libs/hbb_common`** para customizações exclusivas do cliente Windows. Coloque adaptações em `src/`, `flutter/` ou `Cargo.toml` (crate raiz).
- Nunca apague ou sobrescreva os arquivos de documentação da raiz (`EXABIT_AGENTS.md`, `EXABIT_CHANGELOG.md`) ao resolver conflitos de merge.

## 4. Fluxo de Atualização com o Repositório Oficial (`upstream`)

```powershell
git fetch upstream
git merge upstream/master
```
Durante conflitos de merge, procure por `[EXABIT-START]` nos arquivos em conflito e consulte o `EXABIT_CHANGELOG.md` para preservar todas as customizações da Exabit sobre a nova base oficial.

## 5. Compilação Windows (Duas Variantes)

Use o script [`scripts/build_exabit.ps1`](scripts/build_exabit.ps1) (que aplica o mapeamento temporário `subst R:` para evitar erro do `gen_snapshot` com acentuação no caminho `Soluções`):

- **Versão Completa (Admin — `RustDesk-Exabit-1.5.3-install.exe`):**
  ```powershell
  .\scripts\build_exabit.ps1 -Variant full
  ```
- **Versão Exclusiva para Clientes (`RustDesk-Clientes-Exabit-1.5.3-install.exe`):**
  ```powershell
  .\scripts\build_exabit.ps1 -Variant client
  ```
- **Ambas as versões:**
  ```powershell
  .\scripts\build_exabit.ps1 -Variant all
  ```
