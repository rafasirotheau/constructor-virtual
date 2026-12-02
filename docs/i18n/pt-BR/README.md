# Construtor Virtual (Edição Clean-Room em Rust)

🌐 [English](../../../README.md) | **Português (Brasil)**

Um simulador de protoboard e circuitos lógicos digitais multiplataforma e de código aberto escrito em **Rust** (`eframe`/`egui`), oferecendo uma reimplementação clean-room do **Constructor Virtual de Circuitos Digitales 0.9.7** com compatibilidade total de arquivos `.txt` e diversas melhorias modernas de usabilidade.

[![CI](https://github.com/rafasirotheau/constructor-virtual/actions/workflows/ci.yml/badge.svg)](https://github.com/rafasirotheau/constructor-virtual/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/rafasirotheau/constructor-virtual)](https://github.com/rafasirotheau/constructor-virtual/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](../../../LICENSE)

![Área de trabalho da protoboard com os CIs 74LS86 e 74LS08 e a janela interativa de Diagrama Interno / Pinagem](../../images/workspace-pinout-pt-br.jpg)

---

## Origem e Por Que Este Projeto Existe

Este projeto é inspirado e reconstruído via engenharia reversa clean-room a partir do **Constructor Virtual de Circuitos Digitales 0.9.7**, originalmente criado por **Arturo Javier Miguel de Priego Paz Soldán** (`www.tourdigital.net`).

O simulador original é amplamente utilizado em cursos de Eletrônica Digital, mas:
- O aplicativo original é distribuído apenas como um binário de 32 bits **exclusivo para Windows** e possui bugs e limitações antigas de usabilidade.
- Não foi encontrado um repositório público com o código-fonte para relatar problemas ou propor melhorias.

A principal motivação para iniciar este projeto foi simples: **eu uso Arch Linux** e precisava rodar o simulador nativamente para as minhas **aulas de Eletrônica Digital** sem depender de um binário exclusivo de Windows. Depois de realizar a engenharia reversa do aplicativo base para Rust, decidi continuar evoluindo o projeto — adicionando melhorias de qualidade de vida que eu sentia falta na ferramenta original, além de recursos práticos para os laboratórios da disciplina (como diagrama interno/pinagem ao vivo dos CIs, renomeação personalizada de chaves e LEDs, e tabelas exportáveis de Referência Cruzada).

Ao publicar esta reimplementação clean-room em Rust como código aberto, o projeto pode:
1. Compilar e rodar nativamente em **Linux, Windows e macOS**.
2. Abrir e salvar arquivos de circuito **Versão `0.9.7` (`.txt`)** de forma totalmente compatível com o binário original de Windows.
3. Trazer **correções de bugs e melhorias de usabilidade** para estudantes, professores, entusiastas e profissionais.
4. Permanecer **livre e de código aberto (GNU GPL-3.0)** para que qualquer pessoa possa estudar, fazer fork e contribuir com melhorias.

### Engenharia Reversa e Desenvolvimento Assistido por IA
A especificação comportamental em [`docs/SPEC.md`](../../SPEC.md) e a implementação clean-room em Rust foram desenvolvidas com assistência de IA utilizando o **Google Antigravity (`agy`)** com o modelo **Gemini 4 Neon**, em conjunto com o **[REA (Reverse Engineer Anything)](https://github.com/morluto/rea)** para analisar o comportamento do binário original, pinagens dos CIs, geometria das placas e o formato de arquivo `.txt`. Todo o código gerado, a lógica de simulação e as melhorias de interface foram revisados, refinados e validados iterativamente com testes automatizados e arquivos reais da versão `0.9.7`.

---

## Principais Recursos e Melhorias

### Simulador Principal (Paridade Completa 0.9.7)
O Construtor Virtual é uma **bancada virtual interativa de eletrônica digital**: adicione uma protoboard, encaixe **circuitos integrados TTL da família 74LSxx**, conecte fios entre a fonte 5V DC, chaves, botões, geradores de clock, LEDs e displays de 7 segmentos, e simule circuitos lógicos digitais em tempo real antes de montá-los no laboratório físico.

- **88 CIs TTL 74LSxx**: portas lógicas básicas, codificadores, decodificadores (`7447` e `74247`), multiplexadores, ULA `74181`, gerador de paridade `74280`, comparador de magnitude `7485`, somadores `7483A`/`74283`, banco de registradores `74170`, flip-flops, latches, registradores de deslocamento e contadores síncronos/assíncronos.
- **8 Tipos de Placas Interativas**: Fonte DC 5V, Protoboard, Chaves (Interruptores), Botões (Pulsadores), LEDs, Displays de 7 Segmentos (ânodo comum, ativo em nível BAIXO), Temporizador de 4 canais e PLA Programável `4 × 8 × 4`.
- **Segurança Elétrica e Física**: Motor de netlist por union-find, bloqueio de curto-circuito e contenção de barramento com mensagens explicativas, detecção de oscilação por realimentação (limite de 1000 iterações) e clock de 47 ms.
- **100% de Compatibilidade `.txt`**: Abre e salva arquivos exatos da `Versão 0.9.7`, interoperáveis com o programa original de Windows.

### Melhorias de Qualidade de Vida
- **Interface Nativa Multiplataforma**: Executa nativamente em Linux (Wayland/X11), Windows e macOS, com diálogos de arquivo nativos não-bloqueantes.
- **Idiomas em Tempo Real**: Alterne instantaneamente entre **Português (Brasil)**, **English** e **Español** (incluindo a descrição de todos os 88 CIs).
- **Diagrama Interno e Pinagem Interativo (`Diagrama CI`)**: Janela flutuante de referência exibindo os nomes dos pinos de todos os 88 CIs, esquemáticos internos IEEE/ANSI das 18 portas lógicas básicas, indicadores de nível lógico ao vivo, destaque sincronizado ao passar o mouse nas trilhas e seleção clicando no CI.
- **Tabelas de Referência Cruzada Separadas (`Ref. Cruzada`)**: Gera tabelas limpas de **`CI × Protoboard`** e **`CI × CI`** com nomes personalizados de chaves/botões/LEDs (ordem padrão MSB à esquerda: `E7..E0`, `P7..P0`, `7..0`), numeração `#1`/`#2` para CIs duplicados, cópia para área de transferência e exportação em **CSV**, **Markdown (`.md`)** e **Excel (`.xls`)**.
- **Ergonomia Moderna de Canvas**:
  - Zoom suave (`50%–200%`, `Ctrl+Scroll`, `Ctrl+0`) e Pan com o botão do meio do mouse.
  - Desfazer / Refazer em até 64 passos (`Ctrl+Z` / `Ctrl+Y`).
  - Busca rápida de CIs com filtragem em tempo real.
  - Destaque ao vivo da rede elétrica e inspetor de nível lógico ao passar o mouse.
  - Contorno externo de alto contraste para fios pretos/escuros e anéis metálicos nas pontas de conexão.
  - Paleta rápida dinâmica de cores de fios (Vermelho e Preto fixos + até 6 cores em uso removidas automaticamente quando sem fios).
  - Oclusão estrita em Z-order entre placas sobrepostas e arrasto por zona segura do chassi (margem de segurança de 4 px ao redor dos terminais).
  - Menu de contexto ao clicar com o botão direito nas placas (`Renomear canais...` / `Remover placa`) + dicas contextuais na barra de status + Guia Rápido (`F1` / `?`).

![Tabela de Referência Cruzada exibindo ligações CI x Protoboard com opções de exportação em CSV, Markdown e Excel](../../images/cross-reference-pt-br.jpg)

---

## Como Começar

### Baixar Binários Pré-Compilados
Binários pré-compilados para **Linux**, **Windows** e **macOS** são publicados em **GitHub Releases → Assets** a cada nova versão.

### Compilar a partir do Código-Fonte

Requer [Rust](https://www.rust-lang.org/tools/install) (estável, edição 2021).

```bash
git clone https://github.com/rafasirotheau/constructor-virtual.git
cd constructor-virtual
cargo run --release
```

#### Dependências de Sistema no Linux
Os diálogos nativos de arquivo usam `rfd` (`xdg-desktop-portal` / GTK3). No Ubuntu/Debian, pode ser necessário instalar:
```bash
sudo apt-get install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
```

#### Log de Diagnóstico Opcional
Por padrão, o aplicativo **não grava** nenhum arquivo de configuração ou log. Para capturar logs de diagnóstico e backtraces ao relatar um bug:
```bash
cargo run -- --debug
# ou especificando um caminho personalizado:
cargo run -- --log-file ./debug.log
```

---

## Executando Testes e Verificações de Qualidade

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

---

## Como Contribuir

Contribuições, relatos de bugs, traduções e sugestões de recursos são muito bem-vindos!
Consulte o guia [`CONTRIBUTING.md`](CONTRIBUTING.md) para conhecer nossa convenção de branches (`master`, `feat/**`, `fix/**`), o formato obrigatório de títulos de PR (Conventional Commits) e o processo automatizado de release.

---

## Créditos e Licença

- **Conceito Original e Inspiração da Especificação**: *Constructor Virtual de Circuitos Digitales 0.9.7* por Arturo Javier Miguel de Priego Paz Soldán (`www.tourdigital.net`).
- **Reimplementação Clean-Room em Rust e Melhorias**: Veja [`CONTRIBUTORS.md`](../../../CONTRIBUTORS.md).
- **Engenharia Reversa e Ferramentas de IA**: Construído com assistência de IA via **Google Antigravity (`agy`)** (**Gemini 4 Neon**) e [REA (`morluto/rea`)](https://github.com/morluto/rea).
- **Licença**: Licenciado sob a **GNU General Public License v3.0 ou posterior (`GPL-3.0-or-later`)**. Consulte [`LICENSE`](../../../LICENSE) para os termos completos.
