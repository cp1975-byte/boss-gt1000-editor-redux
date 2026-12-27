[English](README.md) · **Português** · [Español](README.es.md) · [Français](README.fr.md)

# Boss GT-1000 Editor Redux

Abre o editor da GT-1000 que já tem, em Linux, Windows e Mac.

O editor oficial para Windows é uma página web dentro de um programa. O Boss GT-1000 Editor Redux lê essa página da **sua
própria cópia** do editor e faz o resto: a janela, a ligação à pedaleira, os ficheiros, a loja de timbres e
a conversão de IR. Nada do editor original vem neste projeto.

> Projeto independente, sem ligação à Roland nem à BOSS. Os nomes são dos seus donos. Leia os termos de
> utilização do editor oficial antes de usar ou partilhar.

![O editor da GT-1000 aberto, com a cadeia de efeitos do patch e os ajustes do amp](docs/images/editor.png)

## Índice

- [Novidades da 0.7.0](#novidades-da-070)
- [Novidades da 0.6.0](#novidades-da-060)
- [O que é preciso](#o-que-é-preciso)
- [Instalar](#instalar)
- [O que foi testado](#o-que-foi-testado)
- [Biblioteca de blocos](#biblioteca-de-blocos)
- [Conversão de IR](#conversão-de-ir)
  - [IR compare (programa à parte)](#ir-compare-programa-à-parte)
  - [Output compare (programa à parte)](#output-compare-programa-à-parte)
- [Criar a partir do código](#criar-a-partir-do-código)

## Novidades da 0.7.0

- **O IR compare e o output compare já se descarregam**: são dois programas à parte, num só ficheiro para cada
  sistema. Antes era preciso compilá-los. Ambos abrem ficheiros com um botão.
- O **output compare** é novo: o que cada AIRD OUTPUT SELECT faz ao som, até oito curvas umas sobre as outras, com
  qualquer tipo de amp. Veja [Output compare](#output-compare-programa-à-parte).
- **Corrigido**: os gráficos dos modos de saída erravam até 3.4 dB, sobretudo acima dos 2 kHz.

## Novidades da 0.6.0

- **Up to 20 ms** (até 20 ms), uma conversão de IR nova, mais próxima do IR real do que a *Closer* com três colunas
  reais: a diferença média desceu de 0.87 para 0.77 dB, de 0.96 para 0.83 dB e de 0.79 para 0.69 dB.
  - Os ecos chegam aos 20 ms em vez de 10.4 ms, por isso guarda mais da coluna e da sala.
  - Guia-se pelo que se ouve: cada frequência conta pelo peso que tem no som.
  - Aceita IRs de qualquer duração e sample rate.
- **As cinco conversões numa só janela** em Windows e Mac, cada uma com uma linha a explicá-la.
- **Os modos de saída em curvas**: o que cada AIRD OUTPUT SELECT faz ao som. Veja
  [docs/output-modes.md](docs/output-modes.md#português).

Estas diferenças são calculadas, não medidas numa pedaleira. Comece com o volume baixo. As versões anteriores
estão nas [novidades](NEWS.md).

## O que é preciso

- O editor oficial da GT-1000 **para Windows** (testado com a versão 4.1.1), também em Linux e Mac. Serve
  qualquer um destes: o `.zip` tal como vem do site da BOSS, o instalador que está dentro dele, ou o `.exe` do
  editor já instalado. Não é preciso instalar nada, nem ter Windows ou Wine.
- A pedaleira ligada por USB. Em Windows, com o controlador (driver) da BOSS.

## Instalar

Descarregue o ficheiro do seu sistema em [Releases](../../releases). O que mudou em cada versão está nas [novidades](NEWS.md).

| Sistema | Ficheiro | O que fazer |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 ou mais recente | `.deb` | `sudo apt install ./boss-gt1000-editor-redux_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./boss-gt1000-editor-redux-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./boss-gt1000-editor-redux-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U boss-gt1000-editor-redux-*.pkg.tar.zst` |
| Outro Linux | `linux.tar.gz` | Extrair e abrir `boss-gt1000-editor-redux`. Precisa de GTK 3, WebKitGTK 4.1, ALSA e glibc 2.35. |
| Windows 10 ou 11 | `windows.zip` | Extrair e abrir `Boss GT-1000 Editor Redux.exe`. Precisa do WebView2, que costuma já vir no Windows. |
| macOS 11 ou mais recente | `mac.zip` | Extrair e abrir `Boss GT-1000 Editor Redux.app`. |

Os ficheiros para Linux são para computadores Intel e AMD de 64 bits.

O **IR compare** e o **output compare** vêm num ficheiro à parte: `tools-windows.zip`, `tools-mac.zip` ou
`tools-linux.tar.gz`. Extraia-o e abra o que quiser; não precisa do editor.

O programa não está assinado, por isso o Windows e o Mac avisam na primeira vez. No Windows: *Mais
informações → Executar mesmo assim*. No Mac: *Definições do Sistema → Privacidade e segurança → Abrir mesmo
assim*.

Na primeira vez, o programa procura o editor instalado e depois o download da BOSS na pasta Transferências
(`gt1000_bts_w….zip`, descomprimido ou não). Se não encontrar nenhum, pede o ficheiro. Só lê dele a interface
do editor e guarda-a na sua própria pasta, por isso o ficheiro pode ser apagado depois.
As poucas mensagens do próprio programa estão em inglês.

## O que foi testado

| | Linux | Windows | Mac |
|---|---|---|---|
| Abrir, ficheiros e conversão de IR, com uma página de teste automática | sim | sim | sim |
| Aberto por uma pessoa com o editor oficial | sim | sim | ainda não |
| Ler os patches de uma GT-1000 | sim | sim | ainda não |
| Carregar um IR na GT-1000 | sim | sim | ainda não |
| Abrir a loja de timbres | sim | ainda não | ainda não |
| Entrar na conta da loja, descarregar e enviar timbres | ainda não | ainda não | ainda não |
| Gravar um patch na GT-1000 | ainda não | ainda não | ainda não |
| Guardar e carregar blocos, com uma página de teste automática | sim | ainda não | ainda não |
| Carregar um bloco numa GT-1000 | ainda não | ainda não | ainda não |

Ainda ninguém o experimentou num Mac com o editor oficial. Se o fizer, conte como correu em
[Issues](../../issues).

Faça uma cópia de segurança da pedaleira antes de gravar nela.

## Biblioteca de blocos

A página de cada bloco (amp, delay, FX, reverb...) tem um botão **LIBRARY** ao lado de STOMPBOX. Guarda
as definições só desse bloco num ficheiro próprio, como a biblioteca de blocos das unidades Fractal, para
as carregar depois no mesmo tipo de bloco de qualquer patch: um amp guardado do AMP 1 carrega no AMP 2,
um FX do FX 1 no FX 4.

- **Save** (guardar): escreva um nome e carregue em Save. Se o nome já existir, pergunta antes de o
  substituir.
- **Load** (carregar): escolha um bloco e carregue em Load (ou clique duas vezes). O editor e a pedaleira
  mudam logo, como quando roda um botão; grave o patch para o manter. O bloco fica ligado ou desligado
  como estava.
- **Open folder** (abrir pasta): os ficheiros ficam em *Documentos/Boss GT-1000 Editor Redux Blocks*, uma pasta por tipo
  de bloco. Ficheiros de outras pessoas copiados para lá aparecem na lista.

A lista tem também 163 blocos **prontos** (READY-MADE), a seguir aos seus: 15 compressores, 23 chorus, 24
distorções, 3 supressores de ruído, 8 equalizadores, 10 delays, 18 master delays, 15 reverbs e 47 FX
(phaser, flanger, tremolo, vibe, rotary, detune, oitavas...). Só usam efeitos que a GT-1000 tem. Ao
escolher um, diz para que serve; dois dos delays seguem o tempo do patch. Um FX pronto muda só o seu
próprio efeito no bloco.

![A biblioteca de um bloco de chorus, com blocos prontos como aparelhos reais](docs/images/library-chorus.png)

66 deles, em **LIKE REAL UNITS**, procuram o som de pedais e racks conhecidos: os quatro botões do chorus
Dimension, o chorus e o eco do Rockman, ecos de fita e de tambor, overdrives e fuzzes clássicos, phasers,
flangers, detuners... O MECHANICS.md diz em que unidade cada um se inspira e de onde vêm os números. Quando
a GT-1000 tem o seu próprio modelo da unidade, o bloco usa-o; os outros aproximam-se com os efeitos gerais
e não vão soar iguais. Os ecos de fita e de tambor precisam da versão 2.00 da GT-1000 ou mais recente.

<img src="docs/images/library-compressor.png" alt="A biblioteca de um bloco de compressor" width="480">

Todos são pontos de partida feitos para este projeto. Muitos foram orientados pelas definições dos blocos
para Fractal que Leon Todd partilha, convertidas por estimativa para os controlos da GT-1000. Nem Leon Todd
nem os fabricantes dessas unidades participam neste projeto. Ainda ninguém ouviu os blocos numa GT-1000:
comece com o volume baixo e ajuste.

A GT-1000 tem de estar ligada. Um bloco que usa um STOMPBOX no patch não é guardado nem carregado
enquanto o STOMPBOX não estiver em OFF, para nunca mudar as definições do próprio stompbox. O STOMPBOX da
GT-1000 guarda dez definições por tipo de efeito dentro da pedaleira; a biblioteca guarda quantas quiser,
no computador.

Carregar numa GT-1000 ligada ainda não foi experimentado numa pedaleira.

## Conversão de IR

A GT-1000 não guarda o IR: guarda uma imitação feita com filtros, ressonâncias e ecos. Ao escolher um
`.wav` há cinco maneiras de a fazer:

<img src="docs/images/ir-conversion.png" alt="A janela com as cinco conversões, cada uma com uma linha a explicá-la" width="480">

- **Like the original** (como o original): o mesmo resultado que o programa do Windows.
- **Closer** (mais fiel): bastante mais fiel do que o original. Primeiro procura como a *Experimental* (até à 0.5.0),
  usando os três filtros que o original deixa sempre vazios nos seus IRs: a maioria das colunas da própria
  pedaleira usa-os (747 de 913 no firmware 4.02). Depois cada eco passa para a amostra onde encaixa melhor
  (as colunas da própria pedaleira também põem ecos em qualquer amostra) e os níveis são afinados outra vez,
  sem deixar que alguns buracos fundos estraguem o resto; quando isso não fica mais fiel, envia o resultado
  da procura. O firmware carrega ambos da mesma forma, mas ainda não foi medido numa pedaleira: baixe
  primeiro o volume e carregue-a num espaço de que não precise.
- **Closer 0.4**: a *Closer* das primeiras versões (até à 0.4.0). Procura a partir dos ajustes do original,
  dentro dos mesmos filtros (os três vazios ficam vazios), por isso é mais rápida mas menos fiel. Com quatro
  IRs reais, de 1.01 a 1.12 dB do IR contra 0.69 a 0.96 dB da *Closer* (média, 60 Hz-10 kHz).
- **Keep the silence** (manter o silêncio): como a *Closer* antes da afinação, mas um IR RAW mantém o silêncio do início
  (até 5 ms). Serve para misturar na pedaleira dois IRs da mesma sessão. Um IR sem esse silêncio (MPT) é
  convertido como nessa procura. Os mesmos cuidados se aplicam.
- **Up to 20 ms** (até 20 ms): parte da mesma procura que a *Closer* e volta a escolher todos os ecos, em qualquer
  amostra até aos 20 ms em vez de 10.4 ms, guiando-se pelo que se ouve de cada frequência. Com três IRs reais, de
  0.69 a 0.83 dB do IR contra 0.79 a 0.96 dB da *Closer*; ganha-se mais em IRs com sala ou microfones afastados.
  Pelo menos 4 dos 32 ecos ficam sempre depois dos 10.4 ms. Demora cerca de um terço a mais, e cerca do triplo num
  IR com muito som tardio. As colunas da própria pedaleira param nos 11.5 ms, e **ainda não se mediu se ela toca
  ecos mais tardios**: baixe o volume primeiro e carregue-o num lugar de que não precise.

O silêncio no início de um IR RAW está lá de propósito: é o tempo que o som levou até ao microfone (cerca de
1 ms por cada 34 cm), para que IRs da mesma sessão se misturem como os microfones reais. A própria GT-1000
não tira nada: quem o tira é a conversão. As três primeiras maneiras tiram-no, como o original, por isso as
versões RAW e MPT de um IR dão o mesmo som, e as duas últimas dessas reutilizam o resultado quando
reconhecem o mesmo IR. Sozinho, um IR com esse silêncio só soa mais tarde, não diferente.

Para o manter, a *Keep the silence* começa os ecos mais tarde e deixa de fora as quatro ressonâncias, que
começam sempre no início. Com três IRs reais ficou mais ou menos tão fiel como a *Closer* da 0.4.0.

### IR compare (programa à parte)

![IR compare: um IR ao lado do que a GT-1000 tocaria com cada conversão](docs/images/ir-compare.png)

O `ir-compare` mostra, para um `.wav`, o que a GT-1000 tocaria com cada uma das cinco conversões ao lado do
próprio IR, quanto se afastam, e, com o `.zip` do firmware do site da BOSS, quão alto fica o resultado ao lado
das 740 colunas da própria pedaleira. Usa a conversão deste programa e lê as colunas do seu ficheiro de
firmware de cada vez; nenhuma está no código. Não faz parte do editor (está em inglês). Vem no ficheiro `tools` dos
[Releases](../../releases). A partir do código:

    cargo run --release --features compare --bin ir-compare -- <ir.wav>

`--report <ir.wav>...` escreve a mesma comparação em texto, sem janela.

### Output compare (programa à parte)

![Output compare: quatro modos de saída uns sobre os outros](docs/images/output-compare.png)

Mostra o que cada AIRD OUTPUT SELECT faz ao som, até oito de cada vez: escolha as saídas à esquerda, o tipo de amp do
patch e com o que comparar (RECORDING com SP TYPE OFF, que é plano, ou qualquer outra saída). Vem no mesmo ficheiro
`tools`.

Precisa do firmware 4.02 da GT-1000, `gt1000_sys_v402.zip` do site da BOSS, e calcula as curvas a partir dele de cada
vez. USER 1, USER 2, LINE/PHONES e BASS AMP NO TWEETER não têm curva; ao apontar para um, diz porquê. Não foi medido
numa pedaleira. As mesmas curvas, todas juntas: [docs/output-modes.md](docs/output-modes.md#português).

Os pormenores estão em [MECHANICS.md](MECHANICS.md) (em inglês).

O que cada modo de saída (AIRD OUTPUT SELECT) faz ao som, em curvas: [docs/output-modes.md](docs/output-modes.md#português).

## Criar a partir do código

Com o [Rust](https://rustup.rs) instalado: `cargo build --release`. O programa fica em `target/release`.
`python3 ci/smoke.py target/release/boss-gt1000-editor-redux` abre-o com uma página de teste e verifica as respostas.
