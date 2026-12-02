# Contribuindo com o Construtor Virtual

🌐 [English](../../../CONTRIBUTING.md) | **Português (Brasil)**

Obrigado por considerar contribuir com o projeto! Seja corrigindo um bug em algum CI 74LSxx, melhorando a ergonomia da interface, adicionando traduções ou escrevendo testes, sua ajuda é muito bem-vinda.

## Código de Conduta

Este projeto segue o [Código de Conduta Contributor Covenant](CODE_OF_CONDUCT.md). Ao participar, espera-se que você respeite e siga este padrão.

---

## Fluxo de Branches e Pull Requests

Utilizamos um fluxo centrado em `master` combinado com releases SemVer automatizados:

### Branches
- **`master`** — Branch principal de integração. Todas as alterações devem passar por Pull Request para `master` antes de serem lançadas. Fazer merge em `master` **não** publica um release imediatamente.
- **`feat/<nome-curto>`** — Novos recursos ou melhorias de UX (ex.: `feat/oscilloscope-probe`, `feat/german-i18n`).
- **`fix/<nome-curto>`** — Correções de bugs (ex.: `fix/74190-ripple-clock`, `fix/wayland-clipboard`).
- **`docs/<nome-curto>`**, **`chore/<nome-curto>`**, **`ci/<nome-curto>`** — Documentação, manutenção ou automações de CI.

### Conventional Commits (Obrigatório nos Títulos de PR)

Os títulos de Pull Request **devem** seguir a especificação [Conventional Commits](https://www.conventionalcommits.org/) (verificado automaticamente pelo CI):

```text
<tipo>(<escopo-opcional>): <descrição curta no imperativo>
```

Exemplos:
- `feat(diagram): show active-low bubble on inverted pins`
- `fix(sim): correct 74LS191 ripple clock polarity`
- `docs(readme): add Arch Linux dependency note`
- `refactor(ui): simplify board handle hit-testing`

Tipos mais comuns:
- `feat` — Novo recurso voltado ao usuário (incrementa a versão **minor** no `release-please`).
- `fix` — Correção de bug (incrementa a versão **patch** no `release-please`).
- `docs` — Apenas documentação.
- `refactor` — Refatoração de código que não corrige bug nem adiciona recurso.
- `test` — Adição ou ajuste de testes.
- `chore` / `ci` / `build` — Ferramentas, dependências ou workflows de CI.

Adicione `!` após o tipo/escopo (ex.: `feat!: ...`) ou um rodapé `BREAKING CHANGE:` para alterações que quebram compatibilidade (incrementa a versão **major**).

---

## Processo Automatizado de Release

Os releases são gerenciados automaticamente pelo [`release-please`](https://github.com/googleapis/release-please):

1. Quando PRs de `feat/**` ou `fix/**` sofrem merge em `master` (via **Squash and merge**), a GitHub Action do `release-please` abre (ou atualiza) um único PR de release com o título **`chore: release <VERSÃO>`**.
2. Esse PR atualiza `Cargo.toml`, `Cargo.lock` e `CHANGELOG.md`, listando todas as novidades e correções ainda não lançadas.
3. Ao fazer merge do PR de release, o fluxo cria automaticamente a tag Git (`v<VERSÃO>`), publica o release em `/releases` e compila/anexa os binários para **Linux, Windows e macOS** em **Assets**.

---

## Ambiente Local de Desenvolvimento

### Pré-requisitos
- Toolchain Rust estável (edição 2021): https://www.rust-lang.org/tools/install
- No Linux, cabeçalhos de desenvolvimento GTK3 para os diálogos nativos de arquivo do `rfd`.

### Antes de Abrir um PR

Certifique-se de que todas as verificações passem localmente (são exatamente os comandos executados no CI):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Referência de Arquitetura
- [`docs/SPEC.md`](../../SPEC.md) — Especificação clean-room de todos os 88 CIs TTL, coordenadas em pixels das placas, geometria dos fios e formato `.txt` da Versão `0.9.7`.
- `src/chips/` — Catálogo de CIs, lógica dos componentes e metadados de pinagem/esquemáticos internos.
- `src/model/` — Placas, terminais e fios ortogonais.
- `src/sim/` — Motor de netlist por union-find, verificações de contenção/curto e laço de simulação.
- `src/io/` — Parser/serializador de circuitos `.txt` Versão `0.9.7` e exportadores de Referência Cruzada.
- `src/ui/` — Interface `eframe`/`egui`, máquina de estados do canvas e diálogos.
- `src/i18n.rs` — Localização em tempo real (**Português (Brasil)**, **English**, **Español**). Ao adicionar textos visíveis na interface, inclua traduções para todos os idiomas suportados.

### Regra de Compatibilidade de Arquivos
Mantenha a leitura e gravação de arquivos `.txt` estritamente compatíveis com os arquivos da **Versão `0.9.7`** gerados pelo simulador original de Windows.
