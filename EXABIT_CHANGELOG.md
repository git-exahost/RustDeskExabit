# Exabit Changelog (`RustDeskExabit`)

Registro de todas as customizações aplicadas sobre o projeto oficial `rustdesk/rustdesk` (`upstream`).
Toda alteração listada aqui possui marcadores `[EXABIT-START]` / `[EXABIT-END]` no código-fonte.

---

## [1.5.4-exabit]

*(Base oficial atualizada para `rustdesk/rustdesk` tag `1.5.4`, preservando todas as customizações abaixo.)*

### `[Exabit Branding]` Logo da Exabit na Tela Principal
- **Objetivo:** Exibir a identidade visual da Exabit acima de **"Your Desktop" / "Sua Área de Trabalho"** via mecanismo nativo `loadLogo()`.
- **Arquivos:**
  - `flutter/assets/logo.png` (copiada de `flutter/ios/Runner/Assets.xcassets/Logo/Logo Exabit.png`)

### `[Disable Auto-Update]` Desativação de Atualização Automática e Status de Versão
- **Objetivo:** Impedir verificações automáticas de atualização online e ocultar o card rosa **"Status / Sua instalação está com uma versão desatualizada."** quando há outra versão instalada no Windows.
- **Arquivos:**
  - `flutter/lib/desktop/pages/desktop_home_page.dart` (`buildHelpCards`: removidos cards de `updateUrl` e `mainIsInstalledLowerVersion()`)
  - `flutter/lib/common.dart` (`checkUpdate()`: transformado em no-op)
  - `src/common.rs` (`check_software_update()`: retorno antecipado sem spawn de thread)

### `[Local Address Book]` Lista de Endereços 100% Local (sem Login / sem Servidor Pro)
- **Objetivo:** Permitir o uso da aba **Lista de endereços** (peers, tags e cores) persistida localmente via `mainLoadAb()` / `mainSaveAb()` sem exigir login em servidor Pro (porta `21114`).
- **Arquivos:**
  - `flutter/lib/common/widgets/address_book.dart` (removido bloqueio `!gFFI.userModel.isLogin`)
  - `flutter/lib/models/ab_model.dart` (`loadCache()`, `pullAb()`, `_ensureLocalAb()`, `LegacyAb.pullAbImpl()`, `LegacyAb.pushAb()`)

### `[Security / UI]` Campo `Key` Mascarado como Senha e Exportação Desativada (Servidor ID/Relay)
- **Objetivo:** Mascarar o campo **Key** na janela **Servidor ID/Relay** com asteriscos (`*`), permitindo digitar ou colar a chave, mas impedindo sua visualização ou cópia, além de desativar/ocultar o botão **Exportar configuração do servidor** (`Export Server Config`).
- **Arquivos:**
  - `flutter/lib/mobile/widgets/dialog.dart` (`obscureText: true`, `obscuringCharacter: '*'`, menu de contexto restrito a Colar)
  - `flutter/lib/common/widgets/setting_widgets.dart` (removido o botão `Export Server Config` de `ServerConfigImportExportWidgets`)

### `[Accessible Devices / Exabit Portal]` Integração da 5ª Aba com o Portal `rustdesk.exabit.com.br`
- **Objetivo:** Reativar a 5ª aba (**Dispositivos acessíveis** / `MyGroup`) exclusivamente na versão Admin (`RustDesk-Exabit`), autenticando com a mesma senha do portal `https://rustdesk.exabit.com.br/login.php` via `peers_api.php` (HTTPS porta `443`, sem `rustdesk-api`) e salvando apenas o `access_token` (`exabit_portal_token`) em `LocalConfig`.
- **Arquivos:**
  - `flutter/lib/models/peer_tab_model.dart` (`isEnabled[4]` reativado para build Admin, mantendo oculto em `isIncomingOnly`)
  - `flutter/lib/models/group_model.dart` (`loginExabitPortal()`, `logoutExabitPortal()`, `_pullExabitPortal()` com `peer.alias` e cache com `_effectiveGroupToken()`)
  - `flutter/lib/common/widgets/my_group.dart` (formulário de senha do Portal Exabit e listagem direta dos peers com botão de logout)
  - `flutter/lib/common/widgets/peers_view.dart` e `peer_tab_page.dart` (`ID Remoto` numérico crescente, `Host Remoto` por IPv4, `Cidade/Estado` crescente, `Status` online+recente primeiro e `Último registro` por `updated_at DESC`)
  - `flutter/lib/consts.dart`, `models/model.dart`, `models/group_model.dart`, `desktop/pages/desktop_home_page.dart` e `common/widgets/peer_card.dart` (destaque em verde adaptável ao tema claro/escuro apenas quando este cliente possui sessão ativa via Relay para o ID)
  - *(No repositório `rustdesk.exabit.com.br`: adicionado `public_html/peers_api.php` enviando `alias: ''` para formatação padrão do ID, `username` com IP, `device_name` com Cidade/UF e `relay` via `top_ips.has_relay`)*

### `[Client-Only]` Build Exclusiva para Clientes (`RustDesk-Clientes-Exabit-<versão>-install.exe`)
- **Objetivo:** Gerar uma variante exclusiva para instalação nos computadores de clientes, apenas para recebimento de suporte (`incoming-only`), ocultando **"Controle um Computador Remoto"**, **"Favoritos"**, **"Descobertos"**, **"Lista de endereços"**, **"Dispositivos acessíveis"**, **busca**, **selecionar**, **alterar visualização** e o botão **Sair** (`Quit`), mantendo habilitada a opção **Trocar de lado** (`Switch Sides` / `is_switch_sides_back`) durante sessões de suporte e bloqueando outras conexões de saída no núcleo Rust.
- **Arquivos:**
  - `Cargo.toml` (adicionada feature opcional `exabit-client-only = []`)
  - `src/common.rs` (função `pub fn is_incoming_only() -> bool`)
  - `src/flutter_ffi.rs`, `src/client.rs`, `src/ui.rs` (uso de `crate::is_incoming_only()`; `is_switch_sides_back` mantido ativo)
  - `flutter/lib/desktop/pages/desktop_home_page.dart` (ocultado botão `Quit` / **Sair** quando `bind.isIncomingOnly()`)
  - `flutter/lib/desktop/pages/desktop_setting_page.dart` (ocultada a opção **ID/Relay Server** quando `bind.isIncomingOnly()`)
  - `build.rs`, `src/common.rs`, `src/rendezvous_mediator.rs` e `src/flutter_ffi.rs` (injeção em tempo de build via variáveis de ambiente locais não versionadas, com ofuscação XOR em memória e bloqueio de leitura/escrita via FFI para servidor ID/Relay/Key na versão exclusiva para clientes)
  - `scripts/build_exabit.ps1` e `.gitignore` (carregamento de `scripts/exabit_client_secrets.ps1` apenas local no `-Variant client`, sem expor segredos no Git)
  - `EXABIT_AGENTS.md`, `EXABIT_CHANGELOG.md`, `GEMINI.md`, `AGENTS.md` (documentação para agentes de IA)
  - `README.md` (aviso de fork não oficial do `rustdesk/rustdesk` e conformidade com a licença `AGPL-3.0`)
