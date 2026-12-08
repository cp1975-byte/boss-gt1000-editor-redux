[English](README.md) · [Português](README.pt.md) · [Español](README.es.md) · **Français**

# Estúdio GT

Ouvre l'éditeur de la GT-1000 que vous avez déjà, sous Linux, Windows et Mac.

L'éditeur officiel pour Windows est une page web dans un programme. Estúdio GT lit cette page dans **votre
propre copie** de l'éditeur et fait le reste : la fenêtre, la connexion au pédalier, les fichiers, la
boutique de sons et la conversion d'IR. Ce projet ne contient rien de l'éditeur d'origine.

> Projet indépendant, sans lien avec Roland ni BOSS. Les noms appartiennent à leurs propriétaires. Lisez les
> conditions d'utilisation de l'éditeur officiel avant d'utiliser ou de partager ce projet.

## Ce qu'il faut

- Le fichier `.exe` de l'éditeur officiel de la GT-1000 **pour Windows** (testé avec la version 4.1.1), même
  sous Linux et Mac. C'est le programme déjà installé, pas l'installateur.
- Le pédalier branché en USB. Sous Windows, avec le pilote BOSS.

## Installer

Téléchargez le fichier de votre système dans [Releases](../../releases). Ce qui a changé dans chaque version est dans les [nouveautés](NEWS.md).

| Système | Fichier | Que faire |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 ou plus récent | `.deb` | `sudo apt install ./estudio-gt_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./estudio-gt-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./estudio-gt-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U estudio-gt-*.pkg.tar.zst` |
| Autre Linux | `linux.tar.gz` | Extraire et ouvrir `estudio-gt`. Nécessite GTK 3, WebKitGTK 4.1, ALSA et glibc 2.35. |
| Windows 10 ou 11 | `windows.zip` | Extraire et ouvrir `Estudio GT.exe`. Nécessite WebView2, en général déjà présent dans Windows. |
| macOS 11 ou plus récent | `mac.zip` | Extraire et ouvrir `Estudio GT.app`. |

Les fichiers pour Linux sont destinés aux ordinateurs Intel et AMD 64 bits.

Le programme n'est pas signé : Windows et Mac affichent donc un avertissement la première fois. Sous
Windows : *Informations complémentaires → Exécuter quand même*. Sur Mac : *Réglages Système →
Confidentialité et sécurité → Ouvrir quand même*.

La première fois, le programme cherche l'éditeur installé. S'il ne le trouve pas, il demande le fichier
`.exe`. Les quelques messages du programme lui-même sont en anglais.

## Ce qui a été testé

| | Linux | Windows | Mac |
|---|---|---|---|
| Ouverture, fichiers et conversion d'IR, avec une page de test automatique | oui | oui | oui |
| Ouvert par une personne avec l'éditeur officiel | oui | oui | pas encore |
| Lire les patches d'une GT-1000 | oui | pas encore | pas encore |
| Charger un IR dans la GT-1000 | oui | pas encore | pas encore |
| Ouvrir la boutique de sons | oui | pas encore | pas encore |
| Se connecter à la boutique, télécharger et envoyer des sons | pas encore | pas encore | pas encore |
| Enregistrer un patch dans la GT-1000 | pas encore | pas encore | pas encore |

Personne ne l'a encore essayé sur un Mac avec l'éditeur officiel. Si vous le faites, dites comment cela
s'est passé dans [Issues](../../issues).

Faites une sauvegarde du pédalier avant d'y enregistrer quoi que ce soit.

## Conversion d'IR

La GT-1000 ne garde pas l'IR : elle garde une imitation faite de filtres, de résonances et d'échos. Quand
vous choisissez un `.wav`, il y a trois façons de la faire :

- **Like the original** (comme l'original) : le même résultat que le programme Windows.
- **Closer** (plus fidèle) : cherche plus longtemps l'imitation la plus proche de l'IR.
- **Experimental** (expérimentale) : encore un peu plus fidèle, et plus lente. Sur les sept filtres que joue la GT-1000,
  l'original en laisse toujours trois vides pour vos IR. La plupart des baffles de la GT-1000 elle-même les
  utilisent (747 sur 913 dans le firmware 4.02), et cette façon aussi. Le firmware charge les deux de la même
  façon ; cela n'a pas encore été mesuré sur un pédalier, donc
  baissez d'abord le volume et chargez-la dans un emplacement dont vous n'avez pas besoin.

Les versions RAW et MPT (phase minimale) d'un IR donnent le même son : toutes les façons enlèvent le retard
avant de convertir, comme le fait l'original, et les deux dernières réutilisent le résultat quand elles
reconnaissent le même IR.

Les détails sont dans [MECHANICS.md](MECHANICS.md) (en anglais).

## Compiler depuis le code

Avec [Rust](https://rustup.rs) installé : `cargo build --release`. Le programme se trouve dans
`target/release`. `python3 ci/smoke.py target/release/estudio-gt` l'ouvre avec une page de test et vérifie
les réponses.
