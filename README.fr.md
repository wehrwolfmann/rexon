[English](README.md) | [Русский](README.ru.md) | [Deutsch](README.de.md) | [简体中文](README.zh-CN.md) | Français | [Español](README.es.md) | [Українська](README.uk.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md)

[![Release](https://img.shields.io/github/v/release/wehrwolfmann/rexon)](https://github.com/wehrwolfmann/rexon/releases/latest) [![CI](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml/badge.svg)](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/wehrwolfmann/rexon)](LICENSE)

# Rexon

![Rexon : un fond d'écran animé de Wallpaper Engine appliqué à tout le bureau](.github/screenshots/live-wallpaper.gif)

[![Télécharger](https://img.shields.io/badge/T%C3%A9l%C3%A9charger-Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora%20%C2%B7%20openSUSE%20%C2%B7%20Arch%20%C2%B7%20AppImage-2EA043?style=for-the-badge)](#installation)

Rexon est un gestionnaire d'environnements de bureau gratuit pour Linux. Dans
une seule fenêtre, il installe, change et supprime des environnements de
bureau, et leur applique des thèmes, des extensions et des fonds d'écran
animés — y compris les fonds d'écran Wallpaper Engine de votre bibliothèque
Steam. Il est aussi conçu pour SteamOS (Steam Deck), où le système est en
lecture seule.

Il s'adresse à ceux qui veulent essayer un autre environnement de bureau —
KDE Plasma, GNOME, Cinnamon, Hyprland et d'autres — ou changer l'apparence de
l'actuel sans devoir d'abord apprendre comment s'appellent les paquets de
chacun, où se trouvent ses fichiers de configuration et ses dossiers de
thèmes.

Rexon est écrit en Rust, son interface en Qt 6 / QML (via [cxx-qt](https://github.com/KDAB/cxx-qt)).
Le programme est jeune : son numéro de version est encore 0.x, et la
plateforme principale de développement et de test est Arch Linux / CachyOS.

⭐ Si Rexon vous est utile, mettez-lui une étoile sur GitHub — cela aide les autres à le trouver et me montre que ce travail sert.

![Rexon : un thème global MATE appliqué — tout le bureau change d'apparence](.github/screenshots/global-theme.gif)

<details>
<summary>▶ L'onglet « Bureaux » en mouvement</summary>
<img src=".github/screenshots/desktops.gif" alt="L'onglet « Bureaux » en mouvement" loading="lazy">
</details>

<details>
<summary>▶ L'onglet Steam en mouvement</summary>
<img src=".github/screenshots/steam.gif" alt="L'onglet Steam en mouvement" loading="lazy">
</details>

<table>
  <tr>
    <td><img src=".github/screenshots/desktops.png" alt="Liste des environnements de bureau et détails de MATE"></td>
    <td><img src=".github/screenshots/global-themes.png" alt="Rexon : thèmes globaux sous MATE — d'abord les thèmes propres au bureau, avec de vrais aperçus"></td>
    <td><img src=".github/screenshots/wallpaper-engine.png" alt="L'onglet Wallpaper Engine avec la bibliothèque de fonds d'écran animés"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/screen-effects.png" alt="Effets d'écran avec aperçus en direct"></td>
    <td><img src=".github/screenshots/conky.png" alt="Catalogue des widgets Conky"></td>
    <td><img src=".github/screenshots/app-style.png" alt="La section « Style des applications » : styles Qt avec des exemples de contrôles en direct"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/steam.png" alt="Vidéo de démarrage Steam à l'ouverture de session"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## Guide

Un guide pas à pas de tous les onglets — « Bureaux », « Apparence »,
« Extensions », Wallpaper Engine, Steam et « Paramètres » — en russe, en
anglais, en allemand, en chinois, en français, en espagnol, en ukrainien, en
polonais et en portugais du Brésil : [guide/](guide/README.md).
Version française : [Bureaux](guide/fr/desktops.md) · [Apparence](guide/fr/appearance.md) · [Extensions](guide/fr/extensions.md) · [Wallpaper Engine](guide/fr/wallpaper-engine.md) · [Steam](guide/fr/steam.md) · [Paramètres](guide/fr/settings.md).

## Fonctionnalités

**Bureaux**

- Installation, changement et suppression d'environnements de bureau : KDE
  Plasma, GNOME, Cinnamon, Xfce, MATE, Budgie, Pantheon, COSMIC, LXQt, Deepin
  (session Treeland uniquement, expérimental, sur les systèmes basés sur
  Arch), Hyprland, Sway, niri, River et Wayfire. À l'installation, vous pouvez
  choisir une session X11 ou Wayland.
- Sous Fedora, openSUSE, Debian, Ubuntu et Linux Mint, les environnements de
  bureau s'installent et se suppriment via PackageKit — le même service que
  celui de la logithèque —, avec la progression affichée dans la fenêtre de Rexon (sous Fedora, sauf les bureaux installés sous forme de groupes de paquets). Les paquets dont d'autres programmes ont besoin restent en place
  quand un bureau est supprimé.
- Sous SteamOS (Steam Deck, Steam Machine), `/usr` est en lecture seule et
  remplacé à chaque mise à jour du système ; Rexon installe donc les
  environnements de bureau sous forme d'images `systemd-sysext` et ne touche pas
  au gestionnaire de paquets.
- Dans les compositeurs « nus » (Sway, Hyprland, niri, River, Wayfire), Rexon
  installe d'emblée un agent polkit pour que les fenêtres de saisie du mot de
  passe puissent s'afficher, et River reçoit un verrouillage d'écran.
- Impossible de supprimer l'environnement de bureau dans lequel vous
  travaillez, ni tout ce sans quoi le système ne démarrerait plus (voir
  [Ce que Rexon fait avec les droits root](#ce-que-rexon-fait-avec-les-droits-root)).
- Gestionnaire de connexion : installation, activation et passage entre SDDM,
  Plasma Login Manager, GDM, LightDM, LXDM, COSMIC Greeter et d'autres, avec
  une méthode enregistrée pour tout remettre comme avant.
- Comparaison côte à côte des environnements de bureau (consommation de
  mémoire, bibliothèque d'interface, compositeur, réglages par défaut).
- Vérification de l'environnement de bureau actuel (paquets manquants,
  réglages) avec réparation en un clic.
- « Comme dans une distribution » : un ensemble d'apparence complet prêt à
  l'emploi (actuellement SteamOS et Garuda Dr460nized), avec la possibilité de
  revenir à l'apparence précédente. Rexon construit lui-même les éléments
  manquants depuis l'AUR et, si la case « Activer aussi mode jeu » est cochée, aussi la
  session de jeu SteamOS.
- Protection de vos applications par défaut (navigateur, terminal, visionneuse),
  que les environnements de bureau aiment réinitialiser lors d'un changement.
  Activée par défaut.

**Apparence**

- Les réglages d'apparence de la « Configuration du système » de KDE Plasma —
  sur chaque environnement de bureau pris en charge, écrits dans ses propres
  réglages : thèmes globaux (en entier ou par parties, et « Enregistrer
  l'apparence actuelle… » enregistre l'apparence actuelle comme thème),
  schémas de couleurs avec éditeur de schémas, couleur d'accentuation,
  « Clair et sombre » — l'alternance programmée des thèmes clair et sombre,
  style des applications, décorations de fenêtres et boutons de la barre de
  titre, polices et gestion des polices avec groupes de polices, flou du fond
  d'écran, sons d'événements et sons d'ambiance.
- Les thèmes GTK s'appliquent aussi aux applications GTK 4 / libadwaita si le
  thème a une version GTK 4, et les vignettes des thèmes montrent de vrais
  contrôles dessinés dans ce thème.
- Des thèmes pour GTK, Qt / Kvantum, les icônes, les curseurs, les polices,
  les boutons de fenêtre, les animations, KDE Plasma, Cinnamon, les
  dispositions de panneau MATE et Deepin — depuis le catalogue OpenDesktop /
  Pling, Cinnamon Spices et l'AUR (pour les paquets AUR, les signes de risque
  sont affichés avant l'installation).
- Actions Nemo et Caja (vos propres entrées dans le menu du gestionnaire de
  fichiers), applets du panneau MATE et section « Menu des applications » — un
  bouton de menu sur le panneau de n'importe quel bureau. Une disposition de
  panneau MATE toute prête installe d'elle-même les applets manquants.
- Curseurs Windows (`.cur` / `.ani`) convertis en Xcursor.
- Thèmes de l'écran de connexion (SDDM) et de l'écran d'amorçage (Plymouth) ;
  Rexon peut installer SDDM et en faire l'écran de connexion par défaut.
- Widgets Conky avec aperçu, une carte de l'écran sur laquelle on les place à
  la souris, une palette de couleurs, l'export en `.rxn` et les thèmes Conky
  Studio ; sous Wayland, via XWayland. Les parties d'un widget sont nommées
  d'après leur contenu (« Heure et système », « Disques et Wi-Fi »), et s'il
  manque un programme à une partie, Rexon le nomme et l'installe avec le
  bouton « Installer ». Rexon ne lance jamais les scripts d'installation
  fournis avec les widgets.
- Les descriptions et les commentaires des boutiques sont traduits dans la
  langue de l'interface directement sur l'ordinateur, sans traducteur en
  ligne ; les modèles de traduction sont téléchargés à la demande.
- Effets d'écran (lignes de balayage, tube cathodique, cassette vidéo,
  pellicule et autres) avec aperçu en direct. Rexon les active sur tout
  l'écran sous Hyprland, GNOME et Cinnamon et, sous KDE Plasma, Pantheon et
  COSMIC, allume le filtre noir et blanc intégré ; sur les autres bureaux,
  la section indique honnêtement ce que le compositeur y permet.
- Sauvegardes des réglages du bureau et entrée de menu de secours
  « Restaurer l'apparence du bureau » (sur tous les bureaux pris en charge)
  au cas où un thème aurait cassé le bureau.
- Extensions GNOME Shell et Cinnamon.

**Fonds d'écran HD**

La section « Apparence » → « Fonds d'écran HD » : des images pour le bureau.

- Deux boutiques : KDE Store et [Wallhaven](https://wallhaven.cc), plus, sous
  Arch, des collections de fonds d'écran de l'AUR. Recherche, tri et, pour
  Wallhaven, filtre selon l'orientation de l'écran. Un seul bouton télécharge
  l'image et la met en fond d'écran.
- « Tous » — KDE Store et Wallhaven dans une seule liste (plus l'AUR sous
  Arch). Pour qu'on voie d'où vient une image, les fonds Wallhaven portent
  l'étiquette « Wallhaven » dans un coin, et les paquets AUR sont marqués
  « 📦 Lot · paquet système · mot de passe ».
- Wallhaven ne fournit que des images sûres à afficher au travail (SFW).
  Wallhaven ne montre les commentaires d'une image qu'à ses membres : ils
  deviennent visibles si vous vous connectez à votre compte Wallhaven
  directement depuis la fiche.
- La grande vue montre le fond d'écran lui-même, et non un aperçu étiré : si
  le fichier est une seule image, Rexon le télécharge et ouvre l'original (en
  4K, par exemple). À l'installation, ce fichier n'est pas téléchargé une
  seconde fois.
- Les collections de fonds d'écran de l'AUR montrent de vraies images. Si les
  fonds ne se trouvent que dans l'archive des sources (comme pour
  `ubuntu-wallpapers`), un bouton « Afficher les images » indique la taille du
  téléchargement : Rexon extrait jusqu'à six images de l'archive et n'installe
  rien. La deuxième vignette de la fiche d'une collection est un collage 2×2
  d'autres fonds de la collection.
- Si Razer Axon est installé dans Wine, sa bibliothèque de fonds d'écran est
  une source de plus dans cette section. Rexon se contente de la lire.
- Liste de lecture de fonds d'écran (bouton « ⚙️ Paramètres » de la section) :
  vidéos, pages web, Flash, images des « Fonds d'écran HD » et fonds Razer Axon
  se succèdent d'eux-mêmes dans une seule liste. Les lignes affichent des
  miniatures, les titres des œuvres et la mention « À l’écran maintenant » ; un
  clic sur une miniature ouvre la grande vue. Les fonds Wallpaper Engine ont
  leur propre liste de lecture, dans l'onglet Wallpaper Engine.

**Extensions**

- Les paquets propres à Rexon, `.rxn` (thèmes, ensembles de fonds d'écran,
  polices, outils pour le bureau et greffons) : installation depuis un fichier
  ou par glisser-déposer dans la fenêtre, activation et désactivation,
  suppression. Tant que rien n'est installé, la page n'affiche que le bouton
  « ＋ Installer depuis un fichier » et une aide expliquant comment créer votre
  propre paquet.
- Les thèmes Windows sont convertis pour Linux à l'installation : thèmes
  (`.themepack`, `.deskthemepack`, `.theme`, `.msstyles`), curseurs (`.cur`,
  `.ani`, `.inf`, `.CurXPTheme`) et icônes (`.ico`, `.icl`, `.7tsp`). Les
  fichiers Windows d'origine — le thème avec toutes ses images, les styles
  visuels, les curseurs et les icônes — sont conservés dans le paquet : on
  peut ainsi tout reconvertir quand le convertisseur s'améliorera, sans rien
  retélécharger.
- Pour créer votre propre extension, voir la
  [référence du format `.rxn`](docs/rxn-format.md) (en anglais) : la structure
  du paquet, tous les types et l'endroit où Rexon les installe.

**Fonds d'écran animés**

- Fonds d'écran vidéo, web et scènes, y compris les fonds d'écran Wallpaper
  Engine que vous avez achetés sur Steam. Ils sont rendus par le moteur
  [waywallen](https://github.com/hypengw/waywallen), et les scènes et fonds web
  Wallpaper Engine par son greffon
  [Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine).
- C'est [waywallen-display](https://github.com/waywallen/waywallen-display) qui
  affiche les fonds sur le bureau : sous KDE Plasma comme greffon de fond
  d'écran, sur les bureaux X11 (MATE, Cinnamon, Xfce) avec son propre client
  X11. Dans les compositeurs de type wlroots — Hyprland, Sway, niri — les fonds
  passent par une couche layer-shell, et sous GNOME et Cinnamon sous Wayland par
  des extensions du shell.
- Sur X11, les fonds d'écran vidéo et web qui ne viennent pas de Wallpaper
  Engine sont affichés par le lecteur de fonds d'écran de Rexon. Les boutons à
  l'intérieur des fonds restent cliquables même sous les icônes du bureau.
- N'importe quel moteur waywallen convient : celui intégré au paquet, celui de
  l'AUR ou celui de Flathub (`org.waywallen.waywallen`).
- Fonds d'écran Flash (`.swf`) via le lecteur intégré [Ruffle](https://ruffle.rs).
- Vidéos de YouTube et de sites semblables comme fonds d'écran (en option,
  nécessite `yt-dlp`).

**Steam**

- Une vidéo de démarrage après la connexion, comme sur le Steam Deck, au choix
  parmi les vidéos de votre bibliothèque Steam ; les vidéos achetées dans la
  boutique des points Steam apparaissent en premier, et chaque vignette lit sa
  vidéo au survol.
- Vos arrière-plans de profil Steam comme fonds d'écran.
- « Vitrines du profil » : Rexon découpe votre image (PNG, JPG ou GIF
  animé) aux dimensions d'une vitrine du profil Steam, montre à quoi ressemblera
  le profil et vous guide pas à pas pour la mise en ligne. Rexon ne met lui-même
  rien en ligne sur Steam.
- Un « Économiseur d'écran » pour Steam Big Picture : un diaporama
  d'illustrations de vos jeux récents et de vos captures d'écran, ou un logo
  rebondissant. Rexon le dépose dans le dossier de Steam ; vous l'activez dans
  les paramètres de Steam.

**Paramètres**

- Langue et habillage de l'interface de Rexon, icône dans la zone de
  notification, bibliothèque de fonds d'écran.
- Copies enregistrées des panneaux, des applets et des raccourcis clavier de
  chaque bureau (Rexon les prend de lui-même avant une installation ou un
  changement de bureau), interrupteur de la protection des applications par
  défaut et import de thèmes Windows.

**Démarrage automatique**

- « Lancer à la connexion » fonctionne sur n'importe quel bureau, y compris
  dans les compositeurs où le démarrage automatique habituel ne se déclenche
  pas toujours, voire jamais (Sway, Hyprland, niri, River, labwc, Wayfire) :
  Rexon ajoute la ligne de lancement à leur configuration et veille à ce que le
  programme ne démarre pas deux fois. Les widgets Conky se lancent de la même
  façon.
- Après la connexion, Rexon vérifie que tout a démarré exactement une fois,
  répare ce qu'il peut et signale le reste. Il n'y a rien à configurer.
- Quand Rexon est désinstallé, il retire ses entrées de démarrage
  automatique ; les widgets Conky continuent de se lancer.

**Accessibilité**

- Chaque bouton, glissière et vignette porte un nom pour le lecteur d'écran
  (Orca), dans les paquets comme dans l'AppImage.
- Le cadre de focus n'apparaît que lorsqu'on utilise le clavier, pas après un
  clic de souris.
- La fenêtre tient aussi sur les écrans en 1366×768 et 1280×800.

**Sécurité du système**

- Avant une mise à jour du système, Rexon prévient si elle installerait un
  ensemble incohérent de paquets Qt (une telle mise à jour partielle laisse
  l'écran de connexion noir).
- Si l'écran de connexion ne démarre malgré tout pas, une explication en texte
  apparaît dans la console au lieu d'un écran noir ; `rexon doctor` affiche le
  même rapport.

## Systèmes pris en charge

| Plateforme | État |
|---|---|
| Arch Linux, CachyOS et les autres distributions basées sur Arch | Plateforme principale : Rexon y est développé et testé. Voir [Installation](#installation). |
| SteamOS (Steam Deck, Steam Machine) | Les environnements de bureau sont installés sous forme d'images `systemd-sysext`, car `/usr` est en lecture seule et remplacé à chaque mise à jour du système. |
| Debian testing, Ubuntu 26.04, Fedora 45, openSUSE Tumbleweed | Paquets prêts à l'emploi pour chaque version ; la CI les installe dans un conteneur propre. Voir [Installation](#installation). |
| Astra Linux CE, ALT Linux, Simply Linux, ROSA, RED OS, Calculate Linux | Rexon connaît les particularités de chacun de ces systèmes et installe les environnements de bureau depuis leurs dépôts. Sous Astra Linux SE, l'environnement logiciel fermé bloque les paquets non signés et, sans lui, les dépôts standard ne proposent que Fly : il faut des dépôts Debian. Les dépôts d'OSnova sont fermés, Rexon n'y installe donc pas de bureaux. Pas encore testé en machine virtuelle. |
| Gentoo, Alpine, Void, Solus | Rexon sait installer des logiciels sur ces systèmes, mais c'est moins testé. Essayez l'AppImage. |
| NixOS | Rexon n'installe pas lui-même les environnements de bureau, il fournit un fragment pour `configuration.nix`. |

Tout est construit pour x86_64. Les paquets deb, rpm et Arch nécessitent Qt 6.9
ou plus récent ; l'AppImage embarque son propre Qt et convient aux systèmes plus
anciens — par exemple Debian 13, Ubuntu 24.04 et Linux Mint 22.

## Installation

[![Debian testing](https://img.shields.io/badge/Debian_testing-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu_26.04-.deb-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Fedora 45](https://img.shields.io/badge/Fedora_45-.rpm-51A2DA?style=for-the-badge&logo=fedora&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![openSUSE Tumbleweed](https://img.shields.io/badge/openSUSE_Tumbleweed-.rpm-73BA25?style=for-the-badge&logo=opensuse&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Arch Linux / CachyOS](https://img.shields.io/badge/Arch_Linux_%7C_CachyOS-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/rexon)
[![AppImage](https://img.shields.io/badge/Autres_syst%C3%A8mes-AppImage-4B5563?style=for-the-badge&logo=appimage&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)

Les boutons mènent à la page de la dernière version publiée (celui d'Arch, à
la page du paquet dans l'AUR) : téléchargez le fichier pour votre système et
exécutez la commande dans le dossier où il a été enregistré. Les paquets pour
Debian, Ubuntu, Fedora et openSUSE intègrent déjà le moteur de fonds d'écran
animés (`waywallen` et Open Wallpaper Engine). Sous Arch, Rexon s'installe
depuis l'AUR avec le moteur — la commande est ci-dessous.

**Quel fichier télécharger**

| Système | Fichier |
|---|---|
| Arch Linux, CachyOS et autres systèmes basés sur Arch (le moteur vient de l'AUR, commande ci-dessous) | `rexon-*-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_*+forky_amd64.deb` |
| Ubuntu 26.04 et ses variantes officielles (Kubuntu, Xubuntu, etc.) | `rexon_*+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-*.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-*.tw.x86_64.rpm` |
| Debian 13, Ubuntu 24.04, Linux Mint 22 et tous les autres systèmes | `Rexon-*-x86_64.AppImage` |
| Ordinateurs ARM64 (aarch64), si la version contient un fichier pour votre architecture | `Rexon-*-aarch64.AppImage` |

Un paquet ne convient qu'à la version du système pour laquelle il a été construit : chacun est construit avec le Qt de cette version. Le paquet pour Debian testing ne s'installe donc pas sur Debian 13.

**Debian testing, Ubuntu 26.04**

```sh
sudo apt install ./rexon_*+forky_amd64.deb         # Debian testing
sudo apt install ./rexon_*+ubuntu26.04_amd64.deb   # Ubuntu 26.04
```

**Fedora 45**

```sh
sudo dnf install ./rexon-*.fc45.x86_64.rpm
```

**openSUSE Tumbleweed**

```sh
sudo zypper install --allow-unsigned-rpm ./rexon-*.tw.x86_64.rpm
```

**Arch Linux / CachyOS** — Rexon est dans l'[AUR](https://aur.archlinux.org/packages/rexon).
Un assistant AUR (`paru`, `yay` ou un autre) l'installe avec le moteur :

```sh
paru -S rexon
```

Si vous utilisez Rexon sous Arch, votez pour [le paquet AUR](https://aur.archlinux.org/packages/rexon) : ce sont les votes qui le font entrer dans des dépôts précompilés comme Chaotic-AUR.

Vous pouvez aussi installer le fichier de la version publiée — le moteur de
l'AUR s'installe alors séparément :

```sh
paru -S waywallen open-wallpaper-engine
sudo pacman -U ./rexon-*-x86_64.pkg.tar.zst
```

Si `waywallen-bin` est installé chez vous, Rexon fonctionne avec lui, mais
`rexon` et `open-wallpaper-engine` de l'AUR ne s'installent pas à côté : ils
exigent `waywallen` avec un numéro de version, et `waywallen-bin` n'en déclare
pas. Dans ce cas, remplacez `waywallen-bin` par `waywallen`. Sous Plasma,
Rexon installe lui-même le greffon de fond d'écran `plasma-wallpaper-waywallen`.
Le code le plus récent de `main` est le paquet `rexon-git`, voir
[Construire depuis les sources](#construire-depuis-les-sources).

**Autres systèmes — AppImage**

```sh
chmod +x Rexon-*-x86_64.AppImage
./Rexon-*-x86_64.AppImage
```

Pour mettre à jour l'AppImage, utilisez AppImageUpdate ou Gear Lever. Le
lecteur d'écran (Orca, par exemple) fonctionne aussi bien avec les paquets
qu'avec l'AppImage.

**Vérification du fichier.** La version contient un seul fichier `SHA256SUMS`
pour tous ses fichiers ; téléchargez-le dans le même dossier et exécutez
`sha256sum -c SHA256SUMS --ignore-missing` — chaque fichier téléchargé doit
afficher `OK`.
L'étiquette de version est signée avec la clé
`B4505C7C7841ECC12D7A0E9D0083083C32159A72`.

## Construire depuis les sources

Sous Arch Linux / CachyOS, installez les dépendances de construction (la liste
reprend `makedepends` et `depends` de [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD)) :

```sh
sudo pacman -S --needed base-devel git rust protobuf gettext \
    qt6-base qt6-declarative qt6-websockets qt6-multimedia qt6-svg qt6-webengine \
    qt6-grpc qt6-shadertools layer-shell-qt wayland libglvnd mpv alsa-lib \
    vulkan-icd-loader openssl polkit pacman-contrib cmake ninja \
    jre-openjdk-headless
```

Java n'est nécessaire qu'à la construction : le lecteur Flash s'en sert pour
compiler ses classes ActionScript.

Construisez ensuite. Toutes les commandes cargo se lancent depuis le
répertoire `rust/` :

```sh
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/rust
cargo build-app       # noyau + fenêtre + ses bibliothèques QML (release)
cargo build-splash    # lecteur de la vidéo de démarrage à la connexion (séparé exprès)
cargo test-core       # tests du noyau, sans Qt
```

> **N'utilisez pas simplement `cargo build --release`.** L'espace de travail
> définit `default-members = ["rexon-core"]` pour que les tests du noyau
> n'aient pas besoin de Qt ; un `cargo build` ordinaire ne construit donc que
> le noyau. Les alias ci-dessus sont définis dans
> [`rust/.cargo/config.toml`](rust/.cargo/config.toml) (`cargo --list` les
> affiche) et ne fonctionnent que si cargo est lancé depuis `rust/`.

L'onglet Wallpaper Engine a besoin de trois modules QML de plus, qui se
construisent avec CMake. Les scripts de `tools/` les placent dans
`~/.local/share/rexon/qml_modules` :

```sh
tools/build_qml_material.sh
tools/build_qml_control.sh
tools/build_qml_qextra.sh    # nécessite lito >= 0.8.11, clang, lld (AUR : lito ou lito-bin)
```

Vous pouvez aussi construire vous-même le paquet de la version pour Arch Linux /
CachyOS : [`packaging/rexon/`](packaging/rexon/) est construit à partir de
l'étiquette de version signée, et `makepkg` en vérifie la signature avec la clé
ci-dessus. Importez la clé une fois et construisez (`lito` n'est nécessaire
qu'à la construction) :

```sh
curl -s https://github.com/wehrwolfmann.gpg | gpg --import
paru -S waywallen open-wallpaper-engine lito
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/packaging/rexon
makepkg -si
```

Sans assistant AUR, construisez chacun des trois de la même façon,
`waywallen` avant `open-wallpaper-engine` :
`git clone https://aur.archlinux.org/<nom>.git && cd <nom> && makepkg -si`.

Pour tout obtenir d'un coup — les modules, les assistants privilégiés et
leurs politiques polkit —, construisez plutôt le paquet (les paquets du
moteur ci-dessus sont aussi nécessaires) :

```sh
cd packaging/aur
makepkg -si
```

## Lancement

Depuis l'arborescence des sources :

```sh
rust/target/release/rexon-main-window
```

Une fois installé depuis le paquet, la commande est `rexon`. Options utiles :

- `rexon --tray` — démarrer dans la zone de notification, sans fenêtre ;
- `rexon --page=<name>` — ouvrir la page voulue ;
- `rexon doctor` — afficher un rapport sur l'écran de connexion et la session,
  sans Qt (utile dans une console texte).

Pour lancer Rexon dans une autre langue, définissez `LANGUAGE`, par exemple
`LANGUAGE=fr rust/target/release/rexon-main-window`, ou choisissez la langue
dans les « Paramètres ».

Lancé depuis l'arborescence des sources, Rexon n'a pas ses assistants
privilégiés installés : les modifications du système passent alors par un
`pkexec` ordinaire, et le mot de passe est demandé à chaque fois.

## Ce que Rexon fait avec les droits root

Rexon lui-même tourne toujours sous votre utilisateur. Tout ce qui nécessite
root passe par un petit ensemble de programmes assistants : ils sont lancés
via `pkexec` sous des actions polkit nommées et n'exécutent que les opérations
d'une liste fermée. Cette section décrit précisément ces assistants et ce
qu'ils refusent.

Exception : Fedora, openSUSE, Debian, Ubuntu et Linux Mint. Si le service
PackageKit tourne sur le système, c'est lui qui installe et supprime les
environnements de bureau, les shells et les gestionnaires de connexion, et le
mot de passe est demandé par polkit via l'action propre à PackageKit, et non
par les assistants de Rexon. Rexon fait d'abord un essai à blanc de
l'opération, sans mot de passe, et si elle devait supprimer d'autres paquets,
il refuse avant même de demander le mot de passe. PackageKit ne sait pas
installer les groupes de paquets de Fedora (par exemple
`@kde-desktop-environment`) : ces bureaux passent par l'ancienne voie, via les
assistants.

### L'assistant de session : un mot de passe par fenêtre

La voie principale est `rexon-priv-helper` (action polkit `org.rexon.session`).

- La première fois que vous faites quelque chose qui nécessite root, Rexon
  lance l'assistant une fois via `pkexec`. La politique est `auth_admin`
  **sans** « keep » : polkit ne retient pas le mot de passe. En revanche,
  l'assistant lui-même vit tant que la fenêtre est ouverte : le mot de passe
  se saisit une fois par session de fenêtre, et non avant chaque opération.
- Tant que l'assistant tourne, les « Paramètres » et le menu de la zone de
  notification affichent « Rexon peut modifier le système jusqu'à la
  fermeture de la fenêtre » et un bouton **« Retirer maintenant »**.
- Le droit de modifier le système disparaît quand :
  1. la fenêtre de Rexon est fermée (y compris réduite dans la zone de
     notification) ou Rexon s'est terminé ;
  2. aucune action privilégiée n'a eu lieu pendant 15 minutes ;
  3. l'écran est verrouillé (vérifié via `loginctl`) ;
  4. l'ordinateur se met en veille.

  Une opération déjà en cours va jusqu'au bout, les nouvelles sont refusées,
  et la suivante redemandera le mot de passe.
- La fenêtre et l'assistant communiquent par une paire de sockets privée.
  L'assistant vérifie qu'à l'autre bout se trouve le même utilisateur qui a
  confirmé le mot de passe (`PKEXEC_UID`), et la fenêtre refuse de lancer
  l'assistant si son fichier ou son répertoire est accessible en écriture à
  quelqu'un d'autre que root.
- La fenêtre transmet **des opérations, pas des commandes** : par exemple
  « installer ces paquets de la table des environnements de bureau » ou
  « placer ce dossier de thème dans le répertoire des thèmes de l'écran de
  connexion ». C'est l'assistant qui construit la commande, à partir de tables
  intégrées à son propre exécutable. Aucun argument ne peut commencer par `-`
  ni contenir de syntaxe du shell, et les fichiers de votre dossier personnel
  sont transmis sous forme de descripteurs de fichiers déjà ouverts, et non de
  chemins que root ouvrirait. Les répertoires de destination sont des
  constantes de l'assistant.
- La version de l'assistant doit correspondre à celle de la fenêtre : après
  une mise à jour, Rexon demande à être relancé plutôt que de parler à une
  autre version.
- Si l'assistant refuse une opération, rien n'est fait, et Rexon **n'essaie
  pas** de la refaire via un `pkexec` ordinaire.
- Chaque opération est consignée dans le journal du système
  (`journalctl -t rexon-priv-helper`).

### Les anciens assistants dédiés

Certaines opérations ne sont pas encore prises en charge par l'assistant de
session (par exemple les overlays Gentoo, la réinitialisation des forks de
Plasma, la réinitialisation du thème Plymouth ou SDDM). Elles passent par
quatre anciens assistants, chacun avec sa propre action polkit et la politique
`auth_admin_keep` (polkit retient le mot de passe quelques minutes pour ce
processus Rexon) :

| Assistant | Action | Rôle |
|---|---|---|
| `rexon-de-helper` | `org.rexon.de-install` | installer un environnement de bureau de la table de Rexon |
| `rexon-pkg-helper` | `org.rexon.pkg` | opérations du gestionnaire de paquets |
| `rexon-stage-helper` | `org.rexon.stage` | copier des dossiers de thèmes dans `/usr/share` |
| `rexon-system-helper` | `org.rexon.system-install` | thèmes de l'écran de connexion et de l'écran d'amorçage |

Ils ont les mêmes listes autorisées et la même liste « ne jamais supprimer »
que l'assistant de session. Le paquet les installe dans `/usr/lib`, et leurs
politiques dans `/usr/share/polkit-1/actions/`.

**En option : sans aucun mot de passe.** L'assistant de premier lancement
propose une règle polkit (`/etc/polkit-1/rules.d/49-rexon-nopasswd.rules`) qui
permet aux administrateurs, dans une session locale active, d'installer sans
mot de passe les environnements de bureau de la liste de Rexon. Elle est
**désactivée par défaut**, ne concerne que `org.rexon.de-install`, et le
paquet ne l'installe jamais. Les thèmes de connexion et d'amorçage et tous les
autres programmes demandent toujours le mot de passe. L'action de session
`org.rexon.session` ne fait jamais partie de cette règle.

### Ce qui peut être installé

Les paquets ne s'installent qu'à partir des tables intégrées à Rexon :
environnements de bureau et leurs parties, gestionnaires de connexion,
dépendances des fonds d'écran vidéo, shells, Conky, parties du panneau MATE,
thèmes d'icônes et de curseurs, ensembles « Comme dans une distribution ». La
fenêtre nomme la table, et l'assistant vérifie chaque nom de paquet avec sa
propre copie de cette table.

**Les paquets AUR ne sont jamais installés automatiquement.** C'est vous qui
lancez chaque construction depuis l'AUR ; elle tourne sous votre utilisateur
via `paru` ou `yay`. Leur `sudo` est remplacé dans Rexon par
`rexon-sudo-shim`, qui n'a aucun droit propre : il ne fait que transmettre
l'appel à `pacman` à l'assistant de session. L'assistant n'installe que les
dépendances de construction présentes dans les dépôts officiels, et seulement
les paquets que vous avez demandé de construire (il lit le nom du paquet dans
chaque paquet construit).

Rexon ne lance jamais en root des scripts d'installation tiers. Le
`install.sh` que certains auteurs de thèmes joignent est ignoré. Les seuls
scripts tiers que Rexon lance tout court sont les scripts d'installation et de
suppression des paquets d'extensions `.rxn` de type `desktop-tool` et
`plugin`, et ils s'exécutent sous votre utilisateur.

### Ce qui n'est jamais supprimé

- **L'environnement de bureau dans lequel vous travaillez.** Le bouton de la
  fenêtre est désactivé, et l'assistant refuserait aussi.
- **Tout ce qu'il faut pour démarrer et administrer le système** : noyaux et
  leurs en-têtes, micrologiciels et microcode, chargeurs d'amorçage (GRUB,
  systemd-boot, Limine), générateurs d'initramfs (mkinitcpio, dracut,
  booster), modules DKMS, pilotes graphiques (NVIDIA, Mesa, Vulkan,
  `xf86-video-*`), `glibc`, `systemd`, `dbus`, `bash`, `coreutils`, les
  gestionnaires de paquets, `sudo`, `polkit`, `openssl` — et Rexon lui-même.
- Quand un environnement de bureau est supprimé, ses dépendances ne sont
  supprimées que si plus rien d'autre dans le système n'en a besoin.
- Un thème d'écran de connexion ou d'écran d'amorçage qui apporte son propre
  code binaire (par exemple un thème Plymouth qui pointe vers son propre
  module `.so`) est refusé avant même la demande de mot de passe.
- Sur les systèmes en lecture seule, Rexon ne touche pas au gestionnaire de
  paquets. Sur SteamOS, les environnements de bureau sont construits sous
  forme d'images `systemd-sysext` dans `/home/.rexon/sysext`, et l'assistant
  correspondant se trouve dans `/var/lib/rexon/bin`, car `/usr` est en lecture
  seule.

### Annulation et restauration

- **Changement de gestionnaire de connexion :** si le nouveau gestionnaire de
  connexion n'a pas pu être activé, le précédent est rétabli. De plus, Rexon
  enregistre la commande qui permet de rétablir le précédent depuis une
  console texte.
- **Échec de l'écran de connexion :** tant que Rexon est installé, chaque
  gestionnaire de connexion a un complément systemd `OnFailure=`
  (`rexon-login-rescue`) qui, au lieu d'un écran noir, affiche une explication
  en texte simple dans la console.
- **Apparence :** ce que Rexon a modifié s'annule avec le bouton « Rétablir
  comme avant ». La disposition des panneaux, les applets et les raccourcis
  clavier de n'importe quel bureau peuvent être sauvegardés et rétablis dans
  l'onglet « Bureaux » → « Outils » (« Sauvegarder le panneau » / « Rétablir le
  panneau ») et dans « Paramètres » → « Protection du panneau ». Chaque bureau pris en charge dispose d'une entrée de menu de secours
  « Restaurer l'apparence du bureau » (`rexon --recover`), qui fonctionne même si la fenêtre de
  Rexon ne démarre pas.
- **Les ensembles « Comme dans une distribution »** retiennent ce qu'ils ont
  modifié et peuvent être annulés.
- **Les thèmes de l'écran de connexion et de l'écran d'amorçage** peuvent être
  réinitialisés aux thèmes standard de la distribution.
- **Les forks thématiques de Plasma** (par exemple AeroThemePlasma) peuvent
  être remplacés par les paquets ordinaires, et après une mise à jour de
  Plasma qui les casse, Rexon peut vous laisser entrer une fois dans le
  système sans eux.

Quand le paquet Rexon est supprimé, ses assistants, ses politiques et ses
unités de secours de la connexion le sont aussi (ce sont des fichiers qui
appartiennent au paquet).

## Questions et réponses

### Les bureaux ne vont-ils pas se gêner ? Pourquoi pas un conteneur ?

Rexon installe les bureaux comme des paquets ordinaires des dépôts de votre
distribution, via son gestionnaire de paquets (pacman, apt, dnf, zypper ou
PackageKit), comme le fait la distribution elle-même. Un conteneur ne convient
pas à un bureau : il a besoin de l'écran de connexion, des pilotes graphiques,
des services systemd, de polkit, du son et du réseau, et depuis un conteneur
cela fonctionne mal ou pas du tout. De plus, chaque bureau embarquerait sa
propre copie de Qt ou de GTK.

L'exception est SteamOS : `/usr` y est en lecture seule et remplacé à chaque
mise à jour du système, c'est pourquoi les bureaux y sont construits sous forme
d'images `systemd-sysext`.

### Que se passe-t-il si Qt ou GTK est mis à jour et qu'un autre bureau attend l'ancienne version ?

Au sein d'un même dépôt, cela n'arrive pas : tous les paquets sont compilés avec
la même version de Qt et de GTK. Quand Qt change, la distribution recompile KDE
Plasma, LXQt et le reste et les publie ensemble.

Ce qui casse, c'est une mise à jour arrivée à moitié : par exemple, `qt6-base`
est déjà nouveau alors que `qt6-declarative` est encore ancien, et l'écran de
connexion reste noir. Sur les systèmes basés sur Arch, Rexon le vérifie avant la
mise à jour : si des ensembles de paquets (modules Qt, Plasma) se retrouveraient
à des versions différentes, il avertit et peut restaurer l'ensemble depuis le
cache de pacman. Les forks de thèmes Plasma de l'AUR (par exemple
AeroThemePlasma) cassés après une mise à jour de Plasma peuvent être recompilés
depuis Rexon.

### Si je supprime GNOME, mon XFCE va-t-il casser ?

Non. Lors de la suppression d'un bureau, Rexon :

- ne permet pas de supprimer le bureau dans lequel vous travaillez, ni ses
  paquets ;
- ignore tout ce dont le système a besoin pour fonctionner et l'écran de
  connexion partagé (par exemple `lightdm` pour Cinnamon et Xfce) ;
- conserve chaque paquet dont a besoin quelque chose en dehors du bureau
  supprimé, avec ses dépendances : GTK et les bibliothèques de XFCE restent ;
- affiche la liste de ce qui a été ignoré parce que d'autres bureaux en ont
  besoin. Si tout s'avère partagé, Rexon ne supprime rien.

Plus de détails dans [Ce qui n'est jamais supprimé](#ce-qui-nest-jamais-supprimé).

### Faut-il réinstaller le système pour essayer un autre bureau ?

Non. Le nouveau bureau s'installe à côté de l'actuel, l'écran de connexion
propose une session de plus, et Rexon conserve vos applications par défaut lors
du changement. Un bureau qui ne vous plaît pas se supprime d'un bouton dans
l'onglet « Bureaux ».

## Traductions

L'interface est traduite avec GNU gettext : un seul catalogue pour le code
Rust et pour les pages QML. Le modèle est [`po/rexon.pot`](po/rexon.pot),
chaque langue est un fichier dans [`po/`](po/). La langue de base est
l'anglais ; il existe des traductions en russe, en allemand, en chinois
simplifié, en français, en espagnol, en ukrainien, en polonais et en portugais
du Brésil. La façon d'ajouter une langue est décrite dans
[`po/README.md`](po/README.md) ; il n'y a pas de code à modifier.

## Remerciements

Les fonds d'écran animés de Rexon reposent sur le travail d'autres personnes :

- **[waywallen](https://github.com/hypengw/waywallen)** de hypengw — MIT. Le
  moteur de fonds d'écran (un service à part) ; le paquet Rexon dépend du
  paquet `waywallen`, et la version avec moteur intégré fournit sa version officielle
  sans modification. L'onglet Wallpaper Engine utilise
  l'interface QML de waywallen avec de petites modifications, qui se trouvent
  dans `data/qt_wallpaper_engine/qml_ui/waywallen/patches/`.
- **[Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine)** —
  GPL-2.0-only. Le greffon de waywallen qui rend les fonds d'écran scènes et
  web. Il tourne dans des processus séparés, lancés par le service waywallen ;
  Rexon n'est pas lié avec lui. Le paquet
  Rexon dépend du paquet `open-wallpaper-engine` ; la version avec moteur intégré fournit
  la version officielle sans modification, avec son code source complet.
- **[waywallen-display](https://github.com/waywallen/waywallen-display)** — le
  greffon de fond d'écran pour KDE Plasma, fourni sans modification.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** (MIT / Apache-2.0) — les
  fonds d'écran Flash ;
  **[QmlMaterial](https://github.com/hypengw/QmlMaterial)** et
  **[QExtra](https://github.com/hypengw/QExtra)** (MIT) — les modules QML de
  l'onglet Wallpaper Engine ; les modèles
  **[Mozilla Translations](https://github.com/mozilla/translations)** avec le
  crate `fxtranslate` (MPL-2.0) — la traduction des descriptions de fonds
  d'écran sans Internet ; **mpv** — le lecteur de la vidéo de démarrage.

Les mêmes remerciements, avec le nom des auteurs, figurent aussi dans le
programme lui-même : menu ☰ → « À propos ».

La liste complète des composants tiers, de leurs licences et de ce qui y a été
modifié se trouve dans le fichier [`NOTICE`](NOTICE).

Rexon n'est ni affilié à Wallpaper Engine, à ses développeurs ou à Valve, ni
approuvé ou parrainé par eux. « Steam », « Steam Deck » et « SteamOS » sont
des marques de Valve Corporation ; tous les autres noms de produits
appartiennent à leurs propriétaires.

## Licence

Rexon est distribué sous la [licence Apache 2.0](LICENSE). Copyright 2026
Wehrwolfmann.

Les composants tiers conservent leurs propres licences (voir
[`NOTICE`](NOTICE)) ; les composants sous GPL qui y sont listés sont des
programmes séparés, fournis avec Rexon, et la licence Apache ne s'applique
pas à eux.

« Rexon » et le logo de Rexon sont des marques de Wehrwolfmann ; la licence
ne donne pas le droit de les utiliser (Apache License 2.0, section 6).

## Contribuer et sécurité

Comment construire, tester et traduire : [CONTRIBUTING.md](CONTRIBUTING.md) ;
comment signaler une vulnérabilité en privé : [SECURITY.md](SECURITY.md).
