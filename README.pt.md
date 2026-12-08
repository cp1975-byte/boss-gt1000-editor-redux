[English](README.md) · **Português** · [Español](README.es.md) · [Français](README.fr.md)

# Estúdio GT

Abre o editor da GT-1000 que já tem, em Linux, Windows e Mac.

O editor oficial para Windows é uma página web dentro de um programa. O Estúdio GT lê essa página da **sua
própria cópia** do editor e faz o resto: a janela, a ligação à pedaleira, os ficheiros, a loja de timbres e
a conversão de IR. Nada do editor original vem neste projeto.

> Projeto independente, sem ligação à Roland nem à BOSS. Os nomes são dos seus donos. Leia os termos de
> utilização do editor oficial antes de usar ou partilhar.

## O que é preciso

- O ficheiro `.exe` do editor oficial da GT-1000 **para Windows** (testado com a versão 4.1.1), também em
  Linux e Mac. É o programa já instalado, não o instalador.
- A pedaleira ligada por USB. Em Windows, com o controlador (driver) da BOSS.

## Instalar

Descarregue o ficheiro do seu sistema em [Releases](../../releases). O que mudou em cada versão está nas [novidades](NEWS.md).

| Sistema | Ficheiro | O que fazer |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 ou mais recente | `.deb` | `sudo apt install ./estudio-gt_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./estudio-gt-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./estudio-gt-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U estudio-gt-*.pkg.tar.zst` |
| Outro Linux | `linux.tar.gz` | Extrair e abrir `estudio-gt`. Precisa de GTK 3, WebKitGTK 4.1, ALSA e glibc 2.35. |
| Windows 10 ou 11 | `windows.zip` | Extrair e abrir `Estudio GT.exe`. Precisa do WebView2, que costuma já vir no Windows. |
| macOS 11 ou mais recente | `mac.zip` | Extrair e abrir `Estudio GT.app`. |

Os ficheiros para Linux são para computadores Intel e AMD de 64 bits.

O programa não está assinado, por isso o Windows e o Mac avisam na primeira vez. No Windows: *Mais
informações → Executar mesmo assim*. No Mac: *Definições do Sistema → Privacidade e segurança → Abrir mesmo
assim*.

Na primeira vez, o programa procura o editor instalado. Se não o encontrar, pede o ficheiro `.exe`.
As poucas mensagens do próprio programa estão em inglês.

## O que foi testado

| | Linux | Windows | Mac |
|---|---|---|---|
| Abrir, ficheiros e conversão de IR, com uma página de teste automática | sim | sim | sim |
| Aberto por uma pessoa com o editor oficial | sim | sim | ainda não |
| Ler os patches de uma GT-1000 | sim | ainda não | ainda não |
| Carregar um IR na GT-1000 | sim | ainda não | ainda não |
| Abrir a loja de timbres | sim | ainda não | ainda não |
| Entrar na conta da loja, descarregar e enviar timbres | ainda não | ainda não | ainda não |
| Gravar um patch na GT-1000 | ainda não | ainda não | ainda não |

Ainda ninguém o experimentou num Mac com o editor oficial. Se o fizer, conte como correu em
[Issues](../../issues).

Faça uma cópia de segurança da pedaleira antes de gravar nela.

## Conversão de IR

A GT-1000 não guarda o IR: guarda uma imitação feita com filtros, ressonâncias e ecos. Ao escolher um
`.wav` há três maneiras de a fazer:

- **Like the original** (como o original): o mesmo resultado que o programa do Windows.
- **Closer** (mais fiel): procura durante mais tempo a imitação mais parecida com o IR.
- **Experimental**: um pouco mais fiel ainda, e mais lenta. Dos sete filtros que a GT-1000 toca, o
  original deixa sempre três vazios nos seus IRs. A maioria das colunas da própria pedaleira usa-os (747 de
  913 no firmware 4.02), e esta maneira também. O firmware carrega ambos da mesma forma; ainda não foi medido numa pedaleira, por isso baixe primeiro o volume e carregue-a num espaço de que
  não precise.

As versões RAW e MPT (fase mínima) de um IR dão o mesmo som: todas as maneiras tiram o atraso antes de
converter, como o original faz, e as duas últimas reutilizam o resultado quando reconhecem o mesmo IR.

Os pormenores estão em [MECHANICS.md](MECHANICS.md) (em inglês).

## Criar a partir do código

Com o [Rust](https://rustup.rs) instalado: `cargo build --release`. O programa fica em `target/release`.
`python3 ci/smoke.py target/release/estudio-gt` abre-o com uma página de teste e verifica as respostas.
