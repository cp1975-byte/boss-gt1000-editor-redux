[English](README.md) · [Português](README.pt.md) · **Español** · [Français](README.fr.md)

# Boss GT-1000 Editor Redux

Abre el editor de la GT-1000 que ya tiene, en Linux, Windows y Mac.

El editor oficial para Windows es una página web dentro de un programa. Boss GT-1000 Editor Redux lee esa página de **su
propia copia** del editor y hace el resto: la ventana, la conexión con la pedalera, los archivos, la tienda
de tonos y la conversión de IR. Este proyecto no incluye nada del editor original.

> Proyecto independiente, sin relación con Roland ni BOSS. Los nombres pertenecen a sus dueños. Lea los
> términos de uso del editor oficial antes de usarlo o compartirlo.

![El editor de la GT-1000 abierto, con la cadena de efectos del patch y los ajustes del ampli](docs/images/editor.png)

## Índice

- [Novedades de la 0.7.0](#novedades-de-la-070)
- [Novedades de la 0.6.0](#novedades-de-la-060)
- [Qué se necesita](#qué-se-necesita)
- [Instalar](#instalar)
- [Qué se ha probado](#qué-se-ha-probado)
- [Biblioteca de bloques](#biblioteca-de-bloques)
- [Conversión de IR](#conversión-de-ir)
  - [IR compare (programa aparte)](#ir-compare-programa-aparte)
  - [Output compare (programa aparte)](#output-compare-programa-aparte)
- [Compilar desde el código](#compilar-desde-el-código)

## Novedades de la 0.7.0

- **IR compare y output compare ya se descargan**: son dos programas aparte, en un solo archivo para cada sistema.
  Antes había que compilarlos. Los dos abren archivos con un botón.
- **Output compare** es nuevo: lo que cada AIRD OUTPUT SELECT hace al sonido, hasta ocho curvas superpuestas, con
  cualquier tipo de ampli. Vea [Output compare](#output-compare-programa-aparte).
- **Corregido**: los gráficos de los modos de salida se desviaban hasta 3.4 dB, sobre todo por encima de 2 kHz.

## Novedades de la 0.6.0

- **Up to 20 ms** (hasta 20 ms), una conversión de IR nueva, más cercana al IR real que *Closer* con tres altavoces
  reales: la diferencia media bajó de 0.87 a 0.77 dB, de 0.96 a 0.83 dB y de 0.79 a 0.69 dB.
  - Los ecos llegan a 20 ms en vez de 10.4 ms, así que conserva más del altavoz y de la sala.
  - Se guía por lo que se oye: cada frecuencia cuenta según su peso en el sonido.
  - Acepta IR de cualquier duración y frecuencia de muestreo.
- **Las cinco conversiones en una sola ventana** en Windows y Mac, cada una con una línea que la explica.
- **Los modos de salida en curvas**: lo que cada AIRD OUTPUT SELECT hace al sonido. Vea
  [docs/output-modes.md](docs/output-modes.md) (en inglés).

Estas diferencias están calculadas, no medidas en una unidad. Empiece con el volumen bajo. Las versiones
anteriores están en las [novedades](NEWS.md).

## Qué se necesita

- El editor oficial de la GT-1000 **para Windows** (probado con la versión 4.1.1), también en Linux y Mac.
  Sirve cualquiera de estos: el `.zip` tal como viene de la web de BOSS, el instalador que lleva dentro o el
  `.exe` del editor ya instalado. No hace falta instalar nada, ni tener Windows o Wine.
- La pedalera conectada por USB. En Windows, con el controlador (driver) de BOSS.

## Instalar

Descargue el archivo de su sistema en [Releases](../../releases). Lo que cambió en cada versión está en las [novedades](NEWS.md).

| Sistema | Archivo | Qué hacer |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 o más reciente | `.deb` | `sudo apt install ./boss-gt1000-editor-redux_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./boss-gt1000-editor-redux-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./boss-gt1000-editor-redux-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U boss-gt1000-editor-redux-*.pkg.tar.zst` |
| Otro Linux | `linux.tar.gz` | Extraer y abrir `boss-gt1000-editor-redux`. Necesita GTK 3, WebKitGTK 4.1, ALSA y glibc 2.35. |
| Windows 10 u 11 | `windows.zip` | Extraer y abrir `Boss GT-1000 Editor Redux.exe`. Necesita WebView2, que suele venir con Windows. |
| macOS 11 o más reciente | `mac.zip` | Extraer y abrir `Boss GT-1000 Editor Redux.app`. |

Los archivos para Linux son para ordenadores Intel y AMD de 64 bits.

**IR compare** y **output compare** vienen en un archivo aparte: `tools-windows.zip`, `tools-mac.zip` o
`tools-linux.tar.gz`. Extráigalo y abra el que quiera; no hace falta el editor.

El programa no está firmado, por lo que Windows y Mac avisan la primera vez. En Windows: *Más información →
Ejecutar de todas formas*. En Mac: *Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente*.

La primera vez, el programa busca el editor instalado y después la descarga de BOSS en la carpeta Descargas
(`gt1000_bts_w….zip`, descomprimido o no). Si no encuentra ninguno, pide el archivo. Solo lee de él la interfaz
del editor y la guarda en su propia carpeta, así que el archivo se puede borrar después.
Los pocos mensajes propios del programa están en inglés.

## Qué se ha probado

| | Linux | Windows | Mac |
|---|---|---|---|
| Abrir, archivos y conversión de IR, con una página de prueba automática | sí | sí | sí |
| Abierto por una persona con el editor oficial | sí | sí | aún no |
| Leer los patches de una GT-1000 | sí | sí | aún no |
| Cargar un IR en la GT-1000 | sí | sí | aún no |
| Abrir la tienda de tonos | sí | aún no | aún no |
| Entrar en la cuenta de la tienda, descargar y subir tonos | aún no | aún no | aún no |
| Guardar un patch en la GT-1000 | aún no | aún no | aún no |
| Guardar y cargar bloques, con una página de prueba automática | sí | aún no | aún no |
| Cargar un bloque en una GT-1000 | aún no | aún no | aún no |

Nadie lo ha probado todavía en un Mac con el editor oficial. Si lo hace, cuente cómo ha ido en
[Issues](../../issues).

Haga una copia de seguridad de la pedalera antes de guardar nada en ella.

## Biblioteca de bloques

La página de cada bloque (amp, delay, FX, reverb...) tiene un botón **LIBRARY** junto a STOMPBOX. Guarda
los ajustes de ese bloque solo en un archivo propio, como la biblioteca de bloques de las unidades
Fractal, para cargarlos después en el mismo tipo de bloque de cualquier patch: un amp guardado desde AMP 1
se carga en AMP 2, un FX de FX 1 en FX 4.

- **Save** (guardar): escriba un nombre y pulse Save. Si el nombre ya existe, pregunta antes de
  sustituirlo.
- **Load** (cargar): elija un bloque y pulse Load (o haga doble clic). El editor y la unidad cambian
  enseguida, como al girar un mando; guarde el patch para conservarlo. El bloque queda encendido o
  apagado como estaba.
- **Open folder** (abrir carpeta): los archivos están en *Documentos/Boss GT-1000 Editor Redux Blocks*, una carpeta por
  tipo de bloque. Los archivos de otras personas copiados allí aparecen en la lista.

La lista tiene también 163 bloques **listos** (READY-MADE), después de los suyos: 15 compresores, 23 chorus,
24 distorsiones, 3 supresores de ruido, 8 ecualizadores, 10 delays, 18 master delays, 15 reverbs y 47 FX
(phaser, flanger, trémolo, vibe, rotary, detune, octavas...). Solo usan efectos que la GT-1000 tiene. Al
elegir uno, dice para qué sirve; dos de los delays siguen el tempo del patch. Un FX listo cambia solo su
propio efecto en el bloque.

![La biblioteca de un bloque de chorus, con bloques listos como aparatos reales](docs/images/library-chorus.png)

66 de ellos, en **LIKE REAL UNITS**, buscan el sonido de pedales y racks conocidos: los cuatro botones del
chorus Dimension, el chorus y el eco del Rockman, ecos de cinta y de tambor, overdrives y fuzzes clásicos,
phasers, flangers, detuners... MECHANICS.md dice en qué unidad se inspira cada uno y de dónde salen los
números. Cuando la GT-1000 tiene su propio modelo de la unidad, el bloque lo usa; los demás se acercan con
los efectos generales y no sonarán igual. Los ecos de cinta y de tambor necesitan la versión 2.00 de la
GT-1000 o posterior.

<img src="docs/images/library-compressor.png" alt="La biblioteca de un bloque de compresor" width="480">

Todos son puntos de partida hechos para este proyecto. Muchos se guiaron por los ajustes de los bloques para
Fractal que comparte Leon Todd, convertidos por estimación a los controles de la GT-1000. Ni Leon Todd ni los
fabricantes de esas unidades participan en este proyecto. Todavía nadie ha escuchado los bloques en una
GT-1000: empiece con el volumen bajo y ajuste.

La GT-1000 tiene que estar conectada. Un bloque que usa un STOMPBOX en el patch no se guarda ni se carga
mientras STOMPBOX no esté en OFF, para no cambiar nunca los ajustes del propio stompbox. El STOMPBOX de la
GT-1000 guarda diez ajustes por tipo de efecto dentro de la unidad; la biblioteca guarda los que quiera,
en el ordenador.

Cargar en una GT-1000 conectada todavía no se ha probado en una unidad.

## Conversión de IR

La GT-1000 no guarda el IR: guarda una imitación hecha con filtros, resonancias y ecos. Al elegir un `.wav`
hay cinco maneras de hacerla:

<img src="docs/images/ir-conversion.png" alt="La ventana con las cinco conversiones, cada una con una línea que la explica" width="480">

- **Like the original** (como el original): el mismo resultado que el programa de Windows.
- **Closer** (más fiel): bastante más fiel que el original. Primero busca como *Experimental* (hasta la 0.5.0),
  usando los tres filtros que el original deja siempre vacíos en sus IR: la mayoría de los altavoces de la
  propia pedalera los usa (747 de 913 en el firmware 4.02). Después cada eco pasa a la muestra donde encaja
  mejor (los altavoces de la propia pedalera también ponen ecos en cualquier muestra) y los niveles se
  ajustan de nuevo, sin dejar que unos pocos huecos profundos estropeen el resto; cuando eso no queda más
  fiel, envía el resultado de la búsqueda. El firmware carga ambos de la misma forma, pero aún no se ha medido
  en una pedalera: baje antes el volumen y cárguela en un espacio que no necesite.
- **Closer 0.4**: la *Closer* de las primeras versiones (hasta la 0.4.0). Busca a partir de los ajustes del
  original, dentro de los mismos filtros (los tres vacíos siguen vacíos), así que es más rápida pero menos
  fiel. Con cuatro IR reales, de 1.01 a 1.12 dB del IR frente a 0.69 a 0.96 dB de *Closer* (media, 60 Hz-10 kHz).
- **Keep the silence** (mantener el silencio): como *Closer* antes del ajuste, pero un IR RAW mantiene el silencio del
  principio (hasta 5 ms). Sirve para mezclar en la pedalera dos IR de la misma sesión. Un IR sin ese
  silencio (MPT) se convierte como en esa búsqueda. Se aplican las mismas precauciones.
- **Up to 20 ms** (hasta 20 ms): parte de la misma búsqueda que *Closer* y vuelve a elegir todos los ecos, en
  cualquier muestra hasta 20 ms en vez de 10.4 ms, guiándose por lo que se oye de cada frecuencia. Con tres IR
  reales, de 0.69 a 0.83 dB del IR frente a 0.79 a 0.96 dB de *Closer*; se gana más con IR con sala o micrófonos
  lejanos. Al menos 4 de los 32 ecos quedan siempre después de 10.4 ms. Tarda cerca de un tercio más, y cerca del
  triple con un IR con mucho sonido tardío. Los altavoces de la propia unidad paran en 11.5 ms, y **aún no se ha
  medido si reproduce ecos más tardíos**: baje el volumen primero y cárguelo en un lugar que no necesite.

El silencio al principio de un IR RAW está a propósito: es el tiempo que tardó el sonido en llegar al micrófono
(alrededor de 1 ms por cada 34 cm), para que los IR de la misma sesión se mezclen como los micrófonos reales.
La propia GT-1000 no quita nada: lo quita la conversión. Las tres primeras maneras lo quitan, como el
original, así que las versiones RAW y MPT de un IR dan el mismo sonido, y las dos últimas de esas reutilizan
el resultado cuando reconocen el mismo IR. Solo, un IR con ese silencio suena más tarde, no distinto.

Para conservarlo, *Keep the silence* empieza los ecos más tarde y deja fuera las cuatro resonancias, que
empiezan siempre al principio. Con tres IR reales quedó más o menos igual de fiel que *Closer* en la 0.4.0.

### IR compare (programa aparte)

![IR compare: un IR junto a lo que la GT-1000 tocaría con cada conversión](docs/images/ir-compare.png)

`ir-compare` muestra, para un `.wav`, lo que la GT-1000 tocaría con cada una de las cinco conversiones junto
al propio IR, cuánto se alejan y, con el `.zip` del firmware de la web de BOSS, lo alto que queda el resultado
junto a los 740 altavoces de la propia pedalera. Usa la conversión de este programa y lee los altavoces de su
archivo de firmware cada vez; ninguno está en el código. No forma parte del editor (está en inglés). Viene en el archivo `tools` de los
[Releases](../../releases). Desde el código:

    cargo run --release --features compare --bin ir-compare -- <ir.wav>

`--report <ir.wav>...` escribe la misma comparación en texto, sin ventana.

### Output compare (programa aparte)

![Output compare: cuatro modos de salida superpuestos](docs/images/output-compare.png)

Muestra lo que cada AIRD OUTPUT SELECT hace al sonido, hasta ocho a la vez: elija las salidas a la izquierda, el tipo
de ampli del patch y con qué comparar (RECORDING con SP TYPE OFF, que es plano, o cualquier otra salida). Viene en el
mismo archivo `tools`.

Necesita el firmware 4.02 de la GT-1000, `gt1000_sys_v402.zip` del sitio de BOSS, y calcula las curvas a partir de él
cada vez. USER 1, USER 2, LINE/PHONES y BASS AMP NO TWEETER no tienen curva; al señalar uno, dice por qué. No se ha
medido en una unidad. Las mismas curvas, todas juntas: [docs/output-modes.md](docs/output-modes.md) (en inglés).

Los detalles están en [MECHANICS.md](MECHANICS.md) (en inglés).

Lo que cada modo de salida (AIRD OUTPUT SELECT) hace al sonido, en curvas: [docs/output-modes.md](docs/output-modes.md) (en inglés).

## Compilar desde el código

Con [Rust](https://rustup.rs) instalado: `cargo build --release`. El programa queda en `target/release`.
`python3 ci/smoke.py target/release/boss-gt1000-editor-redux` lo abre con una página de prueba y comprueba las respuestas.
