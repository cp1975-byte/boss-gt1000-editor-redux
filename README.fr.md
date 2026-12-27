[English](README.md) · [Português](README.pt.md) · [Español](README.es.md) · **Français**

# Boss GT-1000 Editor Redux

Ouvre l'éditeur de la GT-1000 que vous avez déjà, sous Linux, Windows et Mac.

L'éditeur officiel pour Windows est une page web dans un programme. Boss GT-1000 Editor Redux lit cette page dans **votre
propre copie** de l'éditeur et fait le reste : la fenêtre, la connexion au pédalier, les fichiers, la
boutique de sons et la conversion d'IR. Ce projet ne contient rien de l'éditeur d'origine.

> Projet indépendant, sans lien avec Roland ni BOSS. Les noms appartiennent à leurs propriétaires. Lisez les
> conditions d'utilisation de l'éditeur officiel avant d'utiliser ou de partager ce projet.

![L'éditeur de la GT-1000 ouvert, avec la chaîne d'effets du patch et les réglages de l'ampli](docs/images/editor.png)

## Sommaire

- [Nouveautés de la 0.7.0](#nouveautés-de-la-070)
- [Nouveautés de la 0.6.0](#nouveautés-de-la-060)
- [Ce qu'il faut](#ce-quil-faut)
- [Installer](#installer)
- [Ce qui a été testé](#ce-qui-a-été-testé)
- [Bibliothèque de blocs](#bibliothèque-de-blocs)
- [Conversion d'IR](#conversion-dir)
  - [IR compare (programme à part)](#ir-compare-programme-à-part)
  - [Output compare (programme à part)](#output-compare-programme-à-part)
- [Compiler depuis le code](#compiler-depuis-le-code)

## Nouveautés de la 0.7.0

- **IR compare et output compare se téléchargent** : ce sont deux programmes à part, dans un seul fichier pour chaque
  système. Avant, il fallait les compiler. Les deux ouvrent les fichiers avec un bouton.
- **Output compare** est nouveau : ce que chaque AIRD OUTPUT SELECT fait au son, jusqu'à huit courbes superposées, avec
  n'importe quel type d'ampli. Voir [Output compare](#output-compare-programme-à-part).
- **Corrigé** : les graphiques des modes de sortie se trompaient jusqu'à 3.4 dB, surtout au-dessus de 2 kHz.

## Nouveautés de la 0.6.0

- **Up to 20 ms** (jusqu'à 20 ms), une nouvelle conversion d'IR, plus proche du vrai IR que *Closer* avec trois
  baffles réels : la différence moyenne est passée de 0.87 à 0.77 dB, de 0.96 à 0.83 dB et de 0.79 à 0.69 dB.
  - Les échos vont jusqu'à 20 ms au lieu de 10.4 ms : elle garde plus du baffle et de la pièce.
  - Elle se guide sur ce qu'on entend : chaque fréquence compte selon son poids dans le son.
  - Elle accepte des IR de toute durée et de toute fréquence d'échantillonnage.
- **Les cinq conversions dans une seule fenêtre** sous Windows et Mac, chacune avec une ligne qui l'explique.
- **Les modes de sortie en courbes** : ce que chaque AIRD OUTPUT SELECT fait au son. Voir
  [docs/output-modes.md](docs/output-modes.md) (en anglais).

Ces différences sont calculées, pas mesurées sur un appareil. Commencez avec le volume bas. Les versions
précédentes sont dans les [nouveautés](NEWS.md).

## Ce qu'il faut

- L'éditeur officiel de la GT-1000 **pour Windows** (testé avec la version 4.1.1), même sous Linux et Mac.
  N'importe lequel de ces fichiers convient : le `.zip` tel qu'il vient du site de BOSS, l'installateur qu'il
  contient ou le `.exe` de l'éditeur déjà installé. Rien à installer, ni Windows ni Wine.
- Le pédalier branché en USB. Sous Windows, avec le pilote BOSS.

## Installer

Téléchargez le fichier de votre système dans [Releases](../../releases). Ce qui a changé dans chaque version est dans les [nouveautés](NEWS.md).

| Système | Fichier | Que faire |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 ou plus récent | `.deb` | `sudo apt install ./boss-gt1000-editor-redux_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./boss-gt1000-editor-redux-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./boss-gt1000-editor-redux-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U boss-gt1000-editor-redux-*.pkg.tar.zst` |
| Autre Linux | `linux.tar.gz` | Extraire et ouvrir `boss-gt1000-editor-redux`. Nécessite GTK 3, WebKitGTK 4.1, ALSA et glibc 2.35. |
| Windows 10 ou 11 | `windows.zip` | Extraire et ouvrir `Boss GT-1000 Editor Redux.exe`. Nécessite WebView2, en général déjà présent dans Windows. |
| macOS 11 ou plus récent | `mac.zip` | Extraire et ouvrir `Boss GT-1000 Editor Redux.app`. |

Les fichiers pour Linux sont destinés aux ordinateurs Intel et AMD 64 bits.

**IR compare** et **output compare** sont dans un fichier à part : `tools-windows.zip`, `tools-mac.zip` ou
`tools-linux.tar.gz`. Extrayez-le et ouvrez celui que vous voulez ; l'éditeur n'est pas nécessaire.

Le programme n'est pas signé : Windows et Mac affichent donc un avertissement la première fois. Sous
Windows : *Informations complémentaires → Exécuter quand même*. Sur Mac : *Réglages Système →
Confidentialité et sécurité → Ouvrir quand même*.

La première fois, le programme cherche l'éditeur installé, puis le téléchargement de BOSS dans le dossier
Téléchargements (`gt1000_bts_w….zip`, décompressé ou non). S'il ne trouve ni l'un ni l'autre, il demande le
fichier. Il n'en lit que l'interface de l'éditeur et la garde dans son propre dossier : le fichier peut être
supprimé ensuite. Les quelques messages du programme lui-même sont en anglais.

## Ce qui a été testé

| | Linux | Windows | Mac |
|---|---|---|---|
| Ouverture, fichiers et conversion d'IR, avec une page de test automatique | oui | oui | oui |
| Ouvert par une personne avec l'éditeur officiel | oui | oui | pas encore |
| Lire les patches d'une GT-1000 | oui | oui | pas encore |
| Charger un IR dans la GT-1000 | oui | oui | pas encore |
| Ouvrir la boutique de sons | oui | pas encore | pas encore |
| Se connecter à la boutique, télécharger et envoyer des sons | pas encore | pas encore | pas encore |
| Enregistrer un patch dans la GT-1000 | pas encore | pas encore | pas encore |
| Enregistrer et charger des blocs, avec une page de test automatique | oui | pas encore | pas encore |
| Charger un bloc dans une GT-1000 | pas encore | pas encore | pas encore |

Personne ne l'a encore essayé sur un Mac avec l'éditeur officiel. Si vous le faites, dites comment cela
s'est passé dans [Issues](../../issues).

Faites une sauvegarde du pédalier avant d'y enregistrer quoi que ce soit.

## Bibliothèque de blocs

La page de chaque bloc (ampli, delay, FX, reverb...) a un bouton **LIBRARY** à côté de STOMPBOX. Il
garde les réglages de ce seul bloc dans un fichier à part, comme la bibliothèque de blocs des appareils
Fractal, pour les charger plus tard dans le même type de bloc de n'importe quel patch : un ampli
enregistré depuis AMP 1 se charge dans AMP 2, un FX de FX 1 dans FX 4.

- **Save** (enregistrer) : tapez un nom et appuyez sur Save. Si le nom existe déjà, il demande avant de
  le remplacer.
- **Load** (charger) : choisissez un bloc et appuyez sur Load (ou double-cliquez). L'éditeur et
  l'appareil changent tout de suite, comme quand on tourne un bouton ; écrivez le patch pour le garder.
  Le bloc reste allumé ou éteint comme avant.
- **Open folder** (ouvrir le dossier) : les fichiers sont dans *Documents/Boss GT-1000 Editor Redux Blocks*, un dossier
  par type de bloc. Les fichiers d'autres personnes copiés là apparaissent dans la liste.

La liste a aussi 163 blocs **tout prêts** (READY-MADE), après les vôtres : 15 compresseurs, 23 chorus, 24
distorsions, 3 réducteurs de bruit, 8 égaliseurs, 10 delays, 18 master delays, 15 reverbs et 47 FX (phaser,
flanger, trémolo, vibe, rotary, detune, octaves...). Ils n'utilisent que des effets que la GT-1000 a. En
choisir un dit à quoi il sert ; deux des delays suivent le tempo du patch. Un FX tout prêt ne change que son
propre effet dans le bloc.

![La bibliothèque d'un bloc de chorus, avec des blocs prêts comme de vrais appareils](docs/images/library-chorus.png)

66 d'entre eux, sous **LIKE REAL UNITS**, visent des pédales et des racks connus : les quatre boutons du
chorus Dimension, le chorus et l'écho du Rockman, des échos à bande et à tambour, des overdrives et fuzz
classiques, des phasers, flangers, detuners... MECHANICS.md dit de quelle unité chacun s'inspire et d'où
viennent ses valeurs. Quand la GT-1000 a son propre modèle de l'unité, le bloc l'utilise ; les autres s'en
approchent avec les effets généraux et ne sonneront pas pareil. Les échos à bande et à tambour demandent la
version 2.00 de la GT-1000 ou une plus récente.

<img src="docs/images/library-compressor.png" alt="La bibliothèque d'un bloc de compresseur" width="480">

Tous sont des points de départ faits pour ce projet. Beaucoup ont été guidés par les réglages des blocs pour
Fractal que partage Leon Todd, convertis par estimation vers les commandes de la GT-1000. Ni Leon Todd ni les
fabricants de ces unités ne participent à ce projet. Personne n'a encore écouté les blocs sur une GT-1000 :
commencez à bas volume et ajustez.

La GT-1000 doit être connectée. Un bloc qui utilise un STOMPBOX dans le patch n'est ni enregistré ni
chargé tant que STOMPBOX n'est pas sur OFF, pour ne jamais changer les réglages du stompbox lui-même. Le
STOMPBOX de la GT-1000 garde dix réglages par type d'effet dans l'appareil ; la bibliothèque en garde
autant que vous voulez, sur l'ordinateur.

Le chargement dans une GT-1000 connectée n'a pas encore été essayé sur un appareil.

## Conversion d'IR

La GT-1000 ne garde pas l'IR : elle garde une imitation faite de filtres, de résonances et d'échos. Quand
vous choisissez un `.wav`, il y a cinq façons de la faire :

<img src="docs/images/ir-conversion.png" alt="La fenêtre avec les cinq conversions, chacune avec une ligne qui l'explique" width="480">

- **Like the original** (comme l'original) : le même résultat que le programme Windows.
- **Closer** (plus fidèle) : bien plus fidèle que l'original. Elle cherche d'abord comme *Experimental*
  (jusqu'à la 0.5.0), avec les trois filtres que l'original laisse toujours vides pour vos IR : la plupart des
  baffles de la GT-1000 elle-même les utilisent (747 sur 913 dans le firmware 4.02). Puis chaque écho passe à
  l'échantillon où il va le mieux (les baffles de la GT-1000 mettent aussi des échos sur n'importe quel
  échantillon) et les niveaux sont réglés à nouveau, sans laisser quelques creux profonds gâcher le reste ;
  quand ce n'est pas plus fidèle, elle envoie le résultat de la recherche. Le firmware charge les deux de la
  même façon, mais cela n'a pas encore été mesuré sur un pédalier : baissez d'abord le volume et chargez-la
  dans un emplacement dont vous n'avez pas besoin.
- **Closer 0.4** : la *Closer* des premières versions (jusqu'à la 0.4.0). Elle cherche à partir des réglages
  de l'original, dans les mêmes filtres (les trois vides restent vides) : plus rapide, mais moins fidèle. Avec
  quatre IR réels, de 1.01 à 1.12 dB de l'IR contre 0.69 à 0.96 dB pour *Closer* (moyenne, 60 Hz-10 kHz).
- **Keep the silence** (garder le silence) : comme *Closer* avant son réglage, mais un IR RAW garde le silence du début
  (jusqu'à 5 ms). Elle sert à mélanger sur le pédalier deux IR d'une même session. Un IR sans ce silence
  (MPT) est converti comme par cette recherche. Les mêmes précautions s'appliquent.
- **Up to 20 ms** (jusqu'à 20 ms) : part de la même recherche que *Closer*, puis choisit à nouveau tous les échos, sur
  n'importe quel échantillon jusqu'à 20 ms au lieu de 10.4 ms, en se guidant sur ce qu'on entend de chaque
  fréquence. Avec trois IR réels, de 0.69 à 0.83 dB de l'IR contre 0.79 à 0.96 dB pour *Closer* ; on gagne surtout
  avec les IR qui ont de la pièce ou des micros éloignés. Au moins 4 des 32 échos viennent toujours après 10.4 ms.
  Elle prend environ un tiers de temps en plus, et environ trois fois plus pour un IR avec beaucoup de son tardif.
  Les baffles de l'appareil s'arrêtent à 11.5 ms, et **on n'a pas encore mesuré s'il joue des échos plus tardifs** :
  baissez d'abord le volume et chargez-le dans un emplacement dont vous n'avez pas besoin.

Le silence au début d'un IR RAW est voulu : c'est le temps que le son a mis pour atteindre le micro (environ
1 ms tous les 34 cm), pour que des IR d'une même session se mélangent comme les vrais micros. La GT-1000
elle-même n'enlève rien : c'est la conversion qui l'enlève. Les trois premières façons l'enlèvent, comme
l'original, donc les versions RAW et MPT d'un IR donnent le même son, et les deux dernières de celles-ci
réutilisent le résultat quand elles reconnaissent le même IR. Seul, un IR avec ce silence sonne plus tard,
pas autrement.

Pour le garder, *Keep the silence* commence les échos plus tard et laisse de côté les quatre résonances, qui
commencent toujours au début. Avec trois IR réels, elle est restée à peu près aussi fidèle que *Closer* en 0.4.0.

### IR compare (programme à part)

![IR compare : un IR à côté de ce que la GT-1000 jouerait avec chaque conversion](docs/images/ir-compare.png)

`ir-compare` montre, pour un `.wav`, ce que la GT-1000 jouerait avec chacune des cinq conversions à côté de
l'IR lui-même, leur écart, et, avec le `.zip` du firmware du site BOSS, le volume du résultat à côté des 740
baffles de la GT-1000 elle-même. Il utilise la conversion de ce programme et lit les baffles dans votre fichier
de firmware à chaque fois ; aucun n'est dans le code. Il ne fait pas partie de l'éditeur (il est en anglais). Il est dans le fichier `tools` des
[Releases](../../releases). Depuis le code :

    cargo run --release --features compare --bin ir-compare -- <ir.wav>

`--report <ir.wav>...` écrit la même comparaison en texte, sans fenêtre.

### Output compare (programme à part)

![Output compare : quatre modes de sortie superposés](docs/images/output-compare.png)

Montre ce que chaque AIRD OUTPUT SELECT fait au son, jusqu'à huit à la fois : choisissez les sorties à gauche, le type
d'ampli du patch et avec quoi les comparer (RECORDING avec SP TYPE OFF, qui est plat, ou toute autre sortie). Il vient
dans le même fichier `tools`.

Il a besoin du firmware 4.02 de la GT-1000, `gt1000_sys_v402.zip` du site de BOSS, et calcule les courbes à partir de
lui à chaque fois. USER 1, USER 2, LINE/PHONES et BASS AMP NO TWEETER n'ont pas de courbe ; en pointer un dit pourquoi.
Pas mesuré sur un appareil. Les mêmes courbes, toutes ensemble : [docs/output-modes.md](docs/output-modes.md) (en anglais).

Les détails sont dans [MECHANICS.md](MECHANICS.md) (en anglais).

Ce que chaque mode de sortie (AIRD OUTPUT SELECT) fait au son, en courbes : [docs/output-modes.md](docs/output-modes.md) (en anglais).

## Compiler depuis le code

Avec [Rust](https://rustup.rs) installé : `cargo build --release`. Le programme se trouve dans
`target/release`. `python3 ci/smoke.py target/release/boss-gt1000-editor-redux` l'ouvre avec une page de test et vérifie
les réponses.
