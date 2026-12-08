[English](README.md) · [Português](README.pt.md) · **Español** · [Français](README.fr.md)

# Estúdio GT

Abre el editor de la GT-1000 que ya tiene, en Linux, Windows y Mac.

El editor oficial para Windows es una página web dentro de un programa. Estúdio GT lee esa página de **su
propia copia** del editor y hace el resto: la ventana, la conexión con la pedalera, los archivos, la tienda
de tonos y la conversión de IR. Este proyecto no incluye nada del editor original.

> Proyecto independiente, sin relación con Roland ni BOSS. Los nombres pertenecen a sus dueños. Lea los
> términos de uso del editor oficial antes de usarlo o compartirlo.

## Qué se necesita

- El archivo `.exe` del editor oficial de la GT-1000 **para Windows** (probado con la versión 4.1.1),
  también en Linux y Mac. Es el programa ya instalado, no el instalador.
- La pedalera conectada por USB. En Windows, con el controlador (driver) de BOSS.

## Instalar

Descargue el archivo de su sistema en [Releases](../../releases). Lo que cambió en cada versión está en las [novedades](NEWS.md).

| Sistema | Archivo | Qué hacer |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 o más reciente | `.deb` | `sudo apt install ./estudio-gt_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./estudio-gt-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./estudio-gt-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U estudio-gt-*.pkg.tar.zst` |
| Otro Linux | `linux.tar.gz` | Extraer y abrir `estudio-gt`. Necesita GTK 3, WebKitGTK 4.1, ALSA y glibc 2.35. |
| Windows 10 u 11 | `windows.zip` | Extraer y abrir `Estudio GT.exe`. Necesita WebView2, que suele venir con Windows. |
| macOS 11 o más reciente | `mac.zip` | Extraer y abrir `Estudio GT.app`. |

Los archivos para Linux son para ordenadores Intel y AMD de 64 bits.

El programa no está firmado, por lo que Windows y Mac avisan la primera vez. En Windows: *Más información →
Ejecutar de todas formas*. En Mac: *Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente*.

La primera vez, el programa busca el editor instalado. Si no lo encuentra, pide el archivo `.exe`.
Los pocos mensajes propios del programa están en inglés.

## Qué se ha probado

| | Linux | Windows | Mac |
|---|---|---|---|
| Abrir, archivos y conversión de IR, con una página de prueba automática | sí | sí | sí |
| Abierto por una persona con el editor oficial | sí | sí | aún no |
| Leer los patches de una GT-1000 | sí | aún no | aún no |
| Cargar un IR en la GT-1000 | sí | aún no | aún no |
| Abrir la tienda de tonos | sí | aún no | aún no |
| Entrar en la cuenta de la tienda, descargar y subir tonos | aún no | aún no | aún no |
| Guardar un patch en la GT-1000 | aún no | aún no | aún no |

Nadie lo ha probado todavía en un Mac con el editor oficial. Si lo hace, cuente cómo ha ido en
[Issues](../../issues).

Haga una copia de seguridad de la pedalera antes de guardar nada en ella.

## Conversión de IR

La GT-1000 no guarda el IR: guarda una imitación hecha con filtros, resonancias y ecos. Al elegir un `.wav`
hay tres maneras de hacerla:

- **Like the original** (como el original): el mismo resultado que el programa de Windows.
- **Closer** (más fiel): busca durante más tiempo la imitación más parecida al IR.
- **Experimental**: un poco más fiel todavía, y más lenta. De los siete filtros que la GT-1000 reproduce,
  el original deja siempre tres vacíos en sus IR. La mayoría de los altavoces de la propia pedalera los usa
  (747 de 913 en el firmware 4.02), y esta manera también. El firmware carga ambos de la misma forma; aún no se ha medido en una pedalera, así que baje antes el volumen y cárguela en un espacio
  que no necesite.

Las versiones RAW y MPT (fase mínima) de un IR dan el mismo sonido: todas las maneras quitan el retardo antes de
convertir, como hace el original, y las dos últimas reutilizan el resultado cuando reconocen el mismo IR.

Los detalles están en [MECHANICS.md](MECHANICS.md) (en inglés).

## Compilar desde el código

Con [Rust](https://rustup.rs) instalado: `cargo build --release`. El programa queda en `target/release`.
`python3 ci/smoke.py target/release/estudio-gt` lo abre con una página de prueba y comprueba las respuestas.
