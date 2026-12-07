# Estúdio GT

Abre o editor da GT-1000 que já tem, em Linux, Windows e Mac.

O editor oficial para Windows é uma página dentro de um programa. O Estúdio GT lê essa página da
**sua própria cópia** do editor e faz o resto: a janela, a ligação à pedaleira, os ficheiros, a loja de
timbres e a conversão de IR. Nada do editor original vem neste projeto.

> Projeto independente, sem ligação à Roland nem à BOSS. Os nomes são dos seus donos. Leia os termos
> de utilização do editor oficial antes de usar ou partilhar.

## O que é preciso

- O ficheiro `.exe` do editor oficial da GT-1000 **para Windows** (testado com a versão 4.1.1), também
  em Linux e Mac. É o programa já instalado, não o instalador.
- A pedaleira ligada por USB. Em Windows, com o controlador (driver) da BOSS.

## Instalar

Os programas estão em **Releases** ou, para cada alteração, em **Actions → Programas → Artifacts**.

| Sistema | O que fazer |
|---|---|
| Linux | Extrair e abrir `estudio-gt`. Precisa de GTK 3, WebKitGTK 4.1 e ALSA. |
| Windows 10 ou 11 | Extrair e abrir `Estudio GT.exe`. Precisa do WebView2, que costuma já vir no Windows. |
| macOS 11 ou mais recente | Extrair e abrir `Estudio GT.app`. |

O programa não está assinado, por isso o Windows e o Mac avisam na primeira vez. No Windows: *Mais
informações → Executar mesmo assim*. No Mac: *Definições do Sistema → Privacidade e segurança → Abrir
mesmo assim*.

Na primeira vez, o programa procura o editor instalado. Se não o encontrar, pede o ficheiro `.exe`.

## O que foi testado

| | Linux | Windows | Mac |
|---|---|---|---|
| Ler os patches de uma GT-1000 | sim | ainda não | ainda não |
| Carregar um IR na GT-1000 | sim | ainda não | ainda não |
| Abrir a loja de timbres | sim | ainda não | ainda não |
| Entrar na conta da loja, descarregar e enviar timbres | ainda não | ainda não | ainda não |
| Gravar um patch na GT-1000 | ainda não | ainda não | ainda não |

Faça uma cópia de segurança da pedaleira antes de gravar nela.

## Conversão de IR

A GT-1000 não guarda o IR: guarda uma imitação feita com filtros, ressonâncias e ecos. Ao escolher um
`.wav` há duas maneiras de a fazer:

- **Como o original**: o mesmo resultado que o programa do Windows.
- **Mais fiel**: procura durante mais tempo a imitação mais parecida com o IR.

Os pormenores estão em [MECHANICS.md](MECHANICS.md).

## Criar a partir do código

Com [Rust](https://rustup.rs) instalado: `cargo build --release`. O programa fica em `target/release`.
`python3 ci/smoke.py target/release/estudio-gt` abre-o com uma página de teste e verifica as respostas.

---

*English: runs the Windows GT-1000 editor you already own on Linux, Windows and macOS. It reads the
interface from your own copy of the official `.exe`; nothing of it is included here. Not affiliated with
Roland or BOSS.*
