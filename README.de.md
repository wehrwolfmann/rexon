[English](README.md) | [Русский](README.ru.md) | Deutsch | [简体中文](README.zh-CN.md) | [Français](README.fr.md) | [Español](README.es.md) | [Українська](README.uk.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md)

[![Release](https://img.shields.io/github/v/release/wehrwolfmann/rexon)](https://github.com/wehrwolfmann/rexon/releases/latest) [![CI](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml/badge.svg)](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/wehrwolfmann/rexon)](LICENSE)

# Rexon

![Rexon: ein Live-Hintergrund von Wallpaper Engine wird auf den ganzen Desktop angewendet](.github/screenshots/live-wallpaper.gif)

[![Herunterladen](https://img.shields.io/badge/Herunterladen-Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora%20%C2%B7%20openSUSE%20%C2%B7%20Arch%20%C2%B7%20AppImage-2EA043?style=for-the-badge)](#installation)

Rexon ist eine kostenlose Verwaltung für Desktop-Umgebungen unter Linux. In einem einzigen
Fenster installiert, wechselt und entfernt Rexon Desktop-Umgebungen und wendet Designs,
Erweiterungen und Live-Hintergründe auf sie an – auch Wallpaper-Engine-Hintergründe
aus Ihrer Steam-Bibliothek. Rexon ist auch für SteamOS (Steam Deck) ausgelegt, wo das
System schreibgeschützt ist.

Rexon richtet sich an alle, die einen anderen Desktop ausprobieren möchten – KDE
Plasma, GNOME, Cinnamon, Hyprland und weitere – oder das Aussehen des aktuellen
ändern wollen, ohne sich vorher mit den Paketnamen, Konfigurationsdateien und
Design-Ordnern jedes einzelnen Desktops vertraut machen zu müssen.

Rexon ist in Rust geschrieben, die Oberfläche in Qt 6 / QML (über [cxx-qt](https://github.com/KDAB/cxx-qt)).
Das Programm ist noch jung: Die Versionsnummer lautet noch 0.x, und die wichtigste
Plattform für Entwicklung und Tests ist Arch Linux / CachyOS.

⭐ Wenn Rexon Ihnen nützt, geben Sie ihm einen Stern auf GitHub — so finden ihn andere leichter, und ich sehe, dass die Arbeit gebraucht wird.

![Rexon: ein globales MATE-Design wird angewendet – der ganze Desktop ändert sein Aussehen](.github/screenshots/global-theme.gif)

<details>
<summary>▶ Der Reiter „Desktops“ in Bewegung</summary>
<img src=".github/screenshots/desktops.gif" alt="Der Reiter „Desktops“ in Bewegung" loading="lazy">
</details>

<details>
<summary>▶ Der Reiter „Steam“ in Bewegung</summary>
<img src=".github/screenshots/steam.gif" alt="Der Reiter „Steam“ in Bewegung" loading="lazy">
</details>

<table>
  <tr>
    <td><img src=".github/screenshots/desktops.png" alt="Liste der Desktop-Umgebungen mit Details zu MATE"></td>
    <td><img src=".github/screenshots/global-themes.png" alt="Rexon: globale Designs unter MATE – zuerst die eigenen Designs des Desktops, mit echten Vorschauen"></td>
    <td><img src=".github/screenshots/wallpaper-engine.png" alt="Der Reiter Wallpaper Engine mit der Bibliothek der Live-Hintergründe"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/screen-effects.png" alt="Bildschirmeffekte mit Live-Vorschau"></td>
    <td><img src=".github/screenshots/conky.png" alt="Katalog der Conky-Widgets"></td>
    <td><img src=".github/screenshots/app-style.png" alt="Der Bereich „Anwendungsstil“: Qt-Stile mit lebenden Mustern der Bedienelemente"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/steam.png" alt="Steam-Startvideos bei der Anmeldung"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## Handbuch

Eine Schritt-für-Schritt-Anleitung zu allen Reitern – „Desktops“,
„Erscheinungsbild“, „Erweiterungen“, Wallpaper Engine, Steam und „Einstellungen“ –
auf Russisch, Englisch, Deutsch, Chinesisch, Französisch, Spanisch, Ukrainisch, Polnisch
und brasilianischem Portugiesisch: [guide/](guide/README.md).

## Funktionen

**Desktops**

- Desktop-Umgebungen installieren, wechseln und entfernen: KDE Plasma, GNOME,
  Cinnamon, Xfce, MATE, Budgie, Pantheon, COSMIC, LXQt, Deepin (nur die
  Treeland-Sitzung, experimentell, auf Arch-basierten Systemen), Hyprland, Sway,
  niri, River und Wayfire. Bei der Installation lässt sich eine X11- oder
  Wayland-Sitzung wählen.
- Unter Fedora, openSUSE, Debian, Ubuntu und Linux Mint werden Desktops über
  PackageKit installiert und entfernt – denselben Dienst, den auch die
  Softwareverwaltung nutzt –, mit Fortschrittsanzeige im Rexon-Fenster (unter Fedora außer Desktops, die als Paketgruppen installiert werden). Pakete, die
  andere Programme brauchen, bleiben beim Entfernen eines Desktops erhalten.
- Unter SteamOS (Steam Deck, Steam Machine) ist `/usr` schreibgeschützt und wird bei
  jeder Aktualisierung des Betriebssystems ersetzt; deshalb installiert Rexon Desktops
  als `systemd-sysext`-Abbilder und lässt die Paketverwaltung unangetastet.
- In „nackten“ Compositoren (Sway, Hyprland, niri, River, Wayfire) installiert Rexon
  gleich einen polkit-Agenten, damit Passwortabfragen überhaupt erscheinen, und River
  bekommt eine Bildschirmsperre.
- Der Desktop, in dem Sie gerade angemeldet sind, lässt sich nicht entfernen, ebenso
  wenig alles, was das System zum Starten braucht (siehe
  [Was Rexon mit Root-Rechten macht](#was-rexon-mit-root-rechten-macht)).
- Anmeldemanager: SDDM, Plasma Login Manager, GDM, LightDM, LXDM, COSMIC Greeter
  und weitere installieren, aktivieren oder zwischen ihnen wechseln – mit einem
  festgehaltenen Weg zurück.
- Vergleich von Desktops nebeneinander (Speicherverbrauch, Oberflächenbibliothek,
  Compositor, Voreinstellungen).
- Prüfung des aktuellen Desktops (fehlende Pakete, Einstellungen) mit Reparatur per
  Klick.
- „Wie in einer Distribution“: ein komplettes Erscheinungsbild auf einmal anwenden
  (derzeit SteamOS und Garuda Dr460nized) und den vorherigen Zustand wiederherstellen.
  Fehlende Teile aus dem AUR baut Rexon selbst, mit dem Häkchen „Zusätzlich Spielmodus einschalten“ auch die
  SteamOS-Spielsitzung.
- Schutz Ihrer Standardanwendungen (Browser, Terminal, Bildbetrachter), die Desktops
  beim Wechsel gerne zurücksetzen. Standardmäßig aktiviert.

**Erscheinungsbild**

- Die Erscheinungsbild-Einstellungen aus den Systemeinstellungen von KDE Plasma auf
  jedem unterstützten Desktop, geschrieben in dessen eigene Einstellungen: globale
  Designs (komplett oder in Teilen angewendet, dazu „Aktuelles Erscheinungsbild
  speichern…“, um das aktuelle Aussehen als Design zu sichern), Farbschemata mit
  Schema-Editor, Akzentfarbe, „Hell und dunkel“ – zeitgesteuerter Wechsel zwischen
  hellem und dunklem Design, Anwendungsstil, Fensterdekorationen und Schaltflächen
  der Titelleiste, Schriftarten und eine Schriftverwaltung mit Schriftgruppen,
  Weichzeichnen des Hintergrunds, Systemklänge und Hintergrundgeräusche.
- GTK-Designs werden auch auf GTK-4-/libadwaita-Anwendungen übertragen, sofern das
  Design eine Version für GTK 4 mitbringt, und die Design-Kacheln zeigen echte
  Bedienelemente, die in diesem Design gezeichnet sind.
- Designs für GTK, Qt / Kvantum, Symbole, Mauszeiger, Schriftarten, Schaltflächen der Titelleiste,
  Animationen, KDE Plasma, Cinnamon, MATE-Leistenlayouts und Deepin – aus dem
  OpenDesktop-/Pling-Katalog, Cinnamon Spices und dem AUR (bei AUR-Paketen werden
  vor der Installation Risikoanzeichen angezeigt).
- Aktionen für Nemo und Caja (eigene Einträge im Menü des Dateimanagers), Applets für
  die MATE-Leiste und der Bereich „Programmmenü“ – ein Menüknopf für die Leiste jedes
  Desktops. Ein fertiges MATE-Leistenlayout installiert fehlende Applets selbst.
- Windows-Mauszeiger (`.cur` / `.ani`), umgewandelt in Xcursor.
- Designs für den Anmeldebildschirm (SDDM) und den Boot-Bildschirm (Plymouth); SDDM
  kann Rexon installieren und als Standard-Anmeldebildschirm einrichten.
- Conky-Widgets mit Vorschau, einer Bildschirmkarte, auf der man sie mit der Maus
  anordnet, einer Farbpalette, Export als `.rxn` und Designs von Conky Studio; unter
  Wayland über XWayland. Die Teile eines Widgets sind nach ihrem Inhalt benannt
  („Uhrzeit und System“, „Datenträger und Wi-Fi“), und fehlt einem Teil ein Programm,
  nennt Rexon es und installiert es per Klick auf „Installieren“.
  Installationsskripte aus Widgets führt Rexon niemals aus.
- Beschreibungen und Kommentare aus den Stores werden direkt auf dem Rechner in die
  Sprache der Oberfläche übersetzt, ohne Online-Übersetzer; die Übersetzungsmodelle
  werden bei Bedarf heruntergeladen.
- Bildschirmeffekte (Bildzeilen, Röhrenbildschirm, Videokassette, Filmstreifen und weitere) mit
  Live-Vorschau. Rexon schaltet sie unter Hyprland, GNOME und Cinnamon auf dem ganzen
  Bildschirm ein, unter KDE Plasma, Pantheon und COSMIC den eingebauten Schwarzweißfilter; auf
  anderen Desktops sagt der Bereich ehrlich, was der Compositor dort
  erlaubt.
- Sicherungen der Desktop-Einstellungen und ein Notfall-Menüeintrag
  „Erscheinungsbild des Desktops wiederherstellen“ (auf jedem unterstützten Desktop) für den Fall, dass ein
  Design den Desktop beschädigt.
- Erweiterungen für GNOME Shell und Cinnamon.

**HD-Hintergründe**

Der Bereich „Erscheinungsbild“ → „HD-Hintergründe“ – Bilder für den Desktop.

- Zwei Stores: KDE Store und [Wallhaven](https://wallhaven.cc), unter Arch außerdem
  Hintergrundsammlungen aus dem AUR. Suche, Sortierung, bei Wallhaven ein Filter nach
  Bildschirmausrichtung. Ein Klick lädt das Bild herunter und setzt es als
  Hintergrund.
- „Alle“ – KDE Store und Wallhaven in einer Liste (unter Arch dazu das AUR). Damit
  man sieht, woher ein Bild stammt, tragen Wallhaven-Hintergründe in der Ecke die
  Marke „Wallhaven“, und AUR-Pakete sind mit „📦 Set · Systempaket · Passwort“
  gekennzeichnet.
- Von Wallhaven kommen nur arbeitsplatztaugliche Bilder (SFW). Kommentare zu einem
  Bild zeigt Wallhaven nur seinen Mitgliedern – Sie sehen sie, wenn Sie sich direkt
  aus der Karte bei Ihrem Wallhaven-Konto anmelden.
- Die große Ansicht zeigt den Hintergrund selbst, keine hochskalierte Vorschau: Ist
  die Datei ein einzelnes Bild, lädt Rexon sie herunter und öffnet das Original (zum
  Beispiel in 4K). Bei der Installation wird diese Datei nicht noch einmal
  heruntergeladen.
- Hintergrundsammlungen aus dem AUR zeigen echte Bilder. Liegen die Hintergründe nur
  im Quellarchiv (wie bei `ubuntu-wallpapers`), gibt es den Knopf „Bilder zeigen“
  mit der Downloadgröße: Rexon holt bis zu sechs Bilder aus dem Archiv und
  installiert nichts. Das zweite Bild in der Karte einer Sammlung ist eine
  2×2-Collage aus weiteren Hintergründen der Sammlung.
- Ist bei Ihnen Razer Axon in Wine installiert, ist dessen Hintergrundbibliothek eine
  weitere Quelle in diesem Bereich. Rexon liest sie nur.
- Die Hintergrund-Wiedergabeliste (Knopf „⚙️ Einstellungen“ des Bereichs): Videos,
  Webseiten, Flash, Bilder aus „HD-Hintergründe“ und Razer-Axon-Hintergründe wechseln
  sich in einer Liste von selbst ab. Die Zeilen zeigen Miniaturen, die Titel der Werke
  und die Markierung „Gerade auf dem Bildschirm“; ein Klick auf eine Miniatur öffnet
  die große Ansicht. Wallpaper-Engine-Hintergründe haben eine eigene
  Wiedergabeliste – im Reiter Wallpaper Engine.

**Erweiterungen**

- Rexons eigene `.rxn`-Pakete (Designs, Hintergrundsammlungen, Schriften,
  Desktop-Werkzeuge und Plugins): aus einer Datei oder per Ziehen ins Fenster
  installieren, aktivieren und deaktivieren, entfernen. Solange nichts installiert
  ist, zeigt die Seite nur den Knopf „＋ Aus Datei installieren“ und eine Anleitung,
  wie man ein eigenes Paket baut.
- Windows-Designs werden bei der Installation für Linux umgewandelt: Designs
  (`.themepack`, `.deskthemepack`, `.theme`, `.msstyles`), Mauszeiger (`.cur`,
  `.ani`, `.inf`, `.CurXPTheme`) und Symbole (`.ico`, `.icl`, `.7tsp`). Die
  Windows-Originaldateien – das Design mit all seinen Bildern, visuelle Stile,
  Mauszeiger und Symbole – bleiben im Paket erhalten, sodass sich alles neu umwandeln
  lässt, wenn der Konverter besser wird – ohne erneuten Download.
- Wie man eine eigene Erweiterung baut, steht in der
  [Referenz des `.rxn`-Formats](docs/rxn-format.md) (auf Englisch): Paketaufbau,
  alle Typen und wohin Rexon sie installiert.

**Live-Hintergründe**

- Video-, Web- und Szenen-Hintergründe, einschließlich Wallpaper-Engine-Hintergründen,
  die Sie auf Steam besitzen. Dargestellt werden sie von der Engine
  [waywallen](https://github.com/hypengw/waywallen), Szenen und Web-Hintergründe von
  Wallpaper Engine von ihrem Plugin
  [Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine).
- Auf den Desktop bringt die Hintergründe
  [waywallen-display](https://github.com/waywallen/waywallen-display): unter KDE
  Plasma als Hintergrundbild-Plugin, auf X11-Desktops (MATE, Cinnamon, Xfce) über
  einen eigenen X11-Client. In wlroots-artigen Compositoren wie Hyprland, Sway und
  niri laufen die Hintergründe auf einer layer-shell-Ebene, unter GNOME und Cinnamon
  unter Wayland über Shell-Erweiterungen.
- Video- und Web-Hintergründe, die nicht aus Wallpaper Engine stammen, spielt auf X11
  Rexons eigener Hintergrund-Host ab. Knöpfe in den Hintergründen lassen sich sogar
  unter den Desktopsymbolen anklicken.
- Jede waywallen-Engine ist recht: die im Paket eingebaute, die aus dem AUR oder die
  von Flathub (`org.waywallen.waywallen`).
- Flash-Hintergründe (`.swf`) über einen eingebauten [Ruffle](https://ruffle.rs)-Player.
- Videos von YouTube und ähnlichen Seiten als Hintergrund (optional, benötigt `yt-dlp`).

**Steam**

- Ein Startvideo nach der Anmeldung wie auf dem Steam Deck, ausgewählt aus den
  Videos Ihrer Steam-Bibliothek; im Steam-Punkteshop gekaufte Videos stehen ganz
  vorn, und eine Karte spielt ihr Video ab, sobald man mit der Maus darüberfährt.
- Ihre Steam-Profilhintergründe als Hintergrundbilder.
- „Profilvitrinen“: Rexon schneidet Ihr Bild (PNG, JPG oder animiertes GIF) für
  eine Vitrine im Steam-Profil zu, zeigt, wie das Profil aussehen wird, und führt
  Schritt für Schritt durch das Hochladen. Selbst lädt Rexon nichts zu Steam hoch.
- Ein „Bildschirmschoner“ für Steam Big Picture: eine Diashow aus Artwork Ihrer
  zuletzt gespielten Spiele und Ihren Screenshots oder ein springendes Logo. Rexon
  legt ihn in den Steam-Ordner, eingeschaltet wird er in den Steam-Einstellungen.

**Einstellungen**

- Sprache und Oberflächen-Skin, Symbol im Infobereich, eine
  Hintergrundbibliothek.
- Gesicherte Kopien von Leisten, Applets und Tastenkürzeln jedes Desktops (vor
  einer Installation oder einem Wechsel legt Rexon sie selbst an), der Schalter
  für den Schutz der Standardanwendungen und der Import von Windows-Designs.

**Autostart**

- „Bei der Anmeldung starten“ funktioniert auf jedem Desktop, auch in Compositoren,
  in denen der übliche Autostart nicht immer oder gar nicht greift (Sway, Hyprland,
  niri, River, labwc, Wayfire): Rexon trägt eine Startzeile in deren Konfiguration ein
  und achtet darauf, dass das Programm nicht doppelt startet. Genauso werden
  Conky-Widgets gestartet.
- Nach der Anmeldung prüft Rexon, ob alles genau einmal gestartet ist, repariert, was
  es kann, und meldet den Rest. Einzurichten ist dafür nichts.
- Beim Deinstallieren entfernt Rexon seine Autostart-Einträge; Conky-Widgets starten
  weiterhin.

**Barrierefreiheit**

- Jeder Knopf, jeder Schieberegler und jede Kachel hat einen Namen für den
  Screenreader (Orca) – in den Paketen wie im AppImage.
- Der Fokusrahmen erscheint nur bei Bedienung mit der Tastatur, nicht nach einem
  Mausklick.
- Das Fenster passt auch auf Bildschirme mit 1366×768 und 1280×800.

**Systemsicherheit**

- Vor einer Systemaktualisierung warnt Rexon, wenn die Aktualisierung einen nicht
  zusammenpassenden Satz von Qt-Paketen installieren würde (genau die Art von
  Teilaktualisierung, nach der der Anmeldebildschirm schwarz bleibt).
- Startet der Anmeldebildschirm trotzdem nicht, erscheint statt eines schwarzen
  Bildschirms eine Erklärung als Text auf der Konsole; `rexon doctor` gibt denselben
  Bericht aus.

## Unterstützte Systeme

| Plattform | Stand |
|---|---|
| Arch Linux, CachyOS und andere Arch-basierte Distributionen | Hauptplattform: Hier wird Rexon entwickelt und getestet. Siehe [Installation](#installation). |
| SteamOS (Steam Deck, Steam Machine) | Desktops werden als `systemd-sysext`-Abbilder installiert, weil `/usr` schreibgeschützt ist und bei jeder Aktualisierung des Betriebssystems ersetzt wird. |
| Debian testing, Ubuntu 26.04, Fedora 45, openSUSE Tumbleweed | Fertige Pakete zu jeder Veröffentlichung; die CI installiert sie in einem sauberen Container. Siehe [Installation](#installation). |
| Astra Linux CE, ALT Linux, Simply Linux, ROSA, RED OS, Calculate Linux | Rexon kennt die Besonderheiten jedes dieser Systeme und installiert Desktops aus deren Repositorys. Unter Astra Linux SE verhindert die geschlossene Softwareumgebung die Installation unsignierter Pakete; ohne sie gibt es in den Standard-Repositorys nur Fly, nötig sind Debian-Repositorys. Die Repositorys von OSnova sind geschlossen, dort installiert Rexon keine Desktops. In virtuellen Maschinen noch nicht getestet. |
| Gentoo, Alpine, Void, Solus | Rexon weiß, wie man auf diesen Systemen Programme installiert, das ist aber weniger getestet. Probieren Sie das AppImage. |
| NixOS | Rexon installiert Desktops nicht selbst, sondern liefert einen Ausschnitt für `configuration.nix`. |

Alles wird für x86_64 gebaut. Die deb-, rpm- und Arch-Pakete brauchen Qt 6.9 oder
neuer; das AppImage bringt sein eigenes Qt mit und eignet sich für ältere Systeme –
etwa Debian 13, Ubuntu 24.04 und Linux Mint 22.

## Installation

[![Debian testing](https://img.shields.io/badge/Debian_testing-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu_26.04-.deb-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Fedora 45](https://img.shields.io/badge/Fedora_45-.rpm-51A2DA?style=for-the-badge&logo=fedora&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![openSUSE Tumbleweed](https://img.shields.io/badge/openSUSE_Tumbleweed-.rpm-73BA25?style=for-the-badge&logo=opensuse&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Arch Linux / CachyOS](https://img.shields.io/badge/Arch_Linux_%7C_CachyOS-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/rexon)
[![AppImage](https://img.shields.io/badge/Andere_Systeme-AppImage-4B5563?style=for-the-badge&logo=appimage&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)

Die Schaltflächen führen zur Seite der neuesten Veröffentlichung (die
Arch-Schaltfläche zur Paketseite im AUR): Laden Sie die Datei für Ihr System
herunter und führen Sie den Befehl in dem Ordner aus, in dem sie gespeichert
wurde. In den Paketen für Debian, Ubuntu, Fedora und openSUSE ist die Engine für
Live-Hintergründe (`waywallen` und Open Wallpaper Engine) bereits enthalten.
Unter Arch wird Rexon zusammen mit der Engine aus dem AUR installiert – der
Befehl steht unten.

**Welche Datei herunterladen**

| System | Datei |
|---|---|
| Arch Linux, CachyOS und andere Arch-basierte Systeme (die Engine kommt aus dem AUR, Befehl unten) | `rexon-*-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_*+forky_amd64.deb` |
| Ubuntu 26.04 und seine offiziellen Varianten (Kubuntu, Xubuntu usw.) | `rexon_*+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-*.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-*.tw.x86_64.rpm` |
| Debian 13, Ubuntu 24.04, Linux Mint 22 und alle anderen Systeme | `Rexon-*-x86_64.AppImage` |
| Rechner mit ARM64 (aarch64), sofern die Veröffentlichung eine Datei für Ihre Architektur enthält | `Rexon-*-aarch64.AppImage` |

Ein Paket passt nur zu der Systemversion, für die es gebaut wurde: Jedes ist gegen deren Qt gebaut. Das Paket für Debian testing lässt sich daher nicht unter Debian 13 installieren.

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

**Arch Linux / CachyOS** – Rexon ist im [AUR](https://aur.archlinux.org/packages/rexon).
Ein AUR-Helfer (`paru`, `yay` oder ein anderer) installiert es zusammen mit der
Engine:

```sh
paru -S rexon
```

Wenn du Rexon unter Arch nutzt, stimme für [das AUR-Paket](https://aur.archlinux.org/packages/rexon) — nach den Stimmen kommt es in fertige Repositorys wie Chaotic-AUR.

Sie können auch die Datei aus der Veröffentlichung installieren – dann wird die
Engine aus dem AUR separat installiert:

```sh
paru -S waywallen open-wallpaper-engine
sudo pacman -U ./rexon-*-x86_64.pkg.tar.zst
```

Wenn bei Ihnen `waywallen-bin` installiert ist, funktioniert Rexon damit, aber
`rexon` und `open-wallpaper-engine` aus dem AUR lassen sich daneben nicht
installieren: Sie verlangen `waywallen` mit Versionsnummer, und `waywallen-bin`
gibt keine an.
Ersetzen Sie in diesem Fall `waywallen-bin` durch `waywallen`. Unter Plasma
installiert Rexon das Hintergrund-Plugin `plasma-wallpaper-waywallen` selbst.
Den neuesten Code aus `main` liefert das Paket `rexon-git`, siehe
[Aus dem Quellcode bauen](#aus-dem-quellcode-bauen).

**Andere Systeme – AppImage**

```sh
chmod +x Rexon-*-x86_64.AppImage
./Rexon-*-x86_64.AppImage
```

Um das AppImage zu aktualisieren, verwenden Sie AppImageUpdate oder Gear Lever. Ein
Screenreader (zum Beispiel Orca) funktioniert sowohl mit den Paketen als auch mit
dem AppImage.

**Datei prüfen.** Die Veröffentlichung enthält eine Datei `SHA256SUMS` für
alle Dateien; laden Sie sie in denselben Ordner herunter und führen Sie
`sha256sum -c SHA256SUMS --ignore-missing` aus – für jede heruntergeladene
Datei muss die Antwort `OK` lauten. Der
Release-Tag ist mit dem Schlüssel
`B4505C7C7841ECC12D7A0E9D0083083C32159A72` signiert.

## Aus dem Quellcode bauen

Installieren Sie unter Arch Linux / CachyOS die Build-Abhängigkeiten (die Liste
folgt `makedepends` und `depends` in [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD)):

```sh
sudo pacman -S --needed base-devel git rust protobuf gettext \
    qt6-base qt6-declarative qt6-websockets qt6-multimedia qt6-svg qt6-webengine \
    qt6-grpc qt6-shadertools layer-shell-qt wayland libglvnd mpv alsa-lib \
    vulkan-icd-loader openssl polkit pacman-contrib cmake ninja \
    jre-openjdk-headless
```

Java wird nur beim Bauen gebraucht: Der Flash-Player kompiliert damit seine
ActionScript-Klassen.

Dann bauen. Alle cargo-Befehle werden im Verzeichnis `rust/` ausgeführt:

```sh
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/rust
cargo build-app       # Kern + Fenster + seine QML-Bibliotheken (Release)
cargo build-splash    # Player für das Startvideo bei der Anmeldung (absichtlich getrennt)
cargo test-core       # Tests des Kerns, ohne Qt
```

> **Verwenden Sie nicht einfach `cargo build --release`.** Der Workspace setzt
> `default-members = ["rexon-core"]`, damit die Tests des Kerns kein Qt brauchen, und
> ein schlichtes `cargo build` baut deshalb nur den Kern. Die obigen Aliase sind in
> [`rust/.cargo/config.toml`](rust/.cargo/config.toml) definiert (`cargo --list`
> zeigt sie an) und funktionieren nur, wenn cargo in `rust/` ausgeführt wird.

Der Reiter „Wallpaper Engine“ braucht außerdem drei QML-Plugins, die mit CMake
gebaut werden. Die Skripte in `tools/` legen sie in `~/.local/share/rexon/qml_modules` ab:

```sh
tools/build_qml_material.sh
tools/build_qml_control.sh
tools/build_qml_qextra.sh    # benötigt lito >= 0.8.11, clang, lld (AUR: lito oder lito-bin)
```

Das Release-Paket für Arch Linux / CachyOS können Sie auch selbst bauen:
[`packaging/rexon/`](packaging/rexon/) wird aus dem signierten Release-Tag
gebaut, und `makepkg` prüft dessen Signatur gegen den Schlüssel oben.
Importieren Sie den Schlüssel einmalig und bauen Sie (`lito` wird nur zum
Bauen gebraucht):

```sh
curl -s https://github.com/wehrwolfmann.gpg | gpg --import
paru -S waywallen open-wallpaper-engine lito
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/packaging/rexon
makepkg -si
```

Ohne AUR-Helfer bauen Sie jedes der drei Pakete genauso, `waywallen` vor
`open-wallpaper-engine`:
`git clone https://aur.archlinux.org/<name>.git && cd <name> && makepkg -si`.

Um alles auf einmal zu bekommen – die Plugins, die privilegierten Hilfsprogramme
und ihre polkit-Richtlinien –, bauen Sie besser das Paket (die Engine-Pakete
oben werden auch hier gebraucht):

```sh
cd packaging/aur
makepkg -si
```

## Starten

Aus dem Quellbaum:

```sh
rust/target/release/rexon-main-window
```

Nach der Installation aus dem Paket lautet der Befehl `rexon`. Nützliche Optionen:

- `rexon --tray` – im Infobereich ohne Fenster starten;
- `rexon --page=<name>` – eine bestimmte Seite öffnen;
- `rexon doctor` – einen Bericht über Anmeldebildschirm und Sitzung ausgeben, ohne Qt
  (praktisch auf einer Textkonsole).

Um Rexon in einer anderen Sprache zu starten, setzen Sie `LANGUAGE`, zum Beispiel
`LANGUAGE=de rust/target/release/rexon-main-window`, oder wählen Sie die Sprache in
den „Einstellungen“.

Beim Start aus dem Quellbaum sind keine privilegierten Hilfsprogramme installiert;
Systemänderungen laufen dann über ein einfaches `pkexec` und fragen jedes Mal nach
dem Passwort.

## Was Rexon mit Root-Rechten macht

Rexon selbst läuft immer unter Ihrem Benutzer. Alles, was Root-Rechte braucht, läuft
über eine kleine Gruppe von Hilfsprogrammen: Sie werden mit `pkexec` unter benannten
polkit-Aktionen gestartet und führen nur Vorgänge aus einer geschlossenen Liste aus.
Dieser Abschnitt beschreibt genau, um welche Hilfsprogramme es sich handelt und was
sie verweigern.

Eine Ausnahme bilden Fedora, openSUSE, Debian, Ubuntu und Linux Mint: Läuft im System
der Dienst PackageKit, installiert und entfernt er Desktops, Shells und
Anmeldemanager, und nach dem Passwort fragt polkit über die eigene Aktion von
PackageKit – nicht die Hilfsprogramme von Rexon. Vorher spielt Rexon den Vorgang
probeweise ohne Passwort durch; würde er andere Pakete entfernen, bricht Rexon ab,
noch bevor nach dem Passwort gefragt wird. Fedora-Paketgruppen (zum Beispiel
`@kde-desktop-environment`) kann PackageKit nicht installieren – solche Desktops
gehen den bisherigen Weg über die Hilfsprogramme.

### Das Sitzungs-Hilfsprogramm: ein Passwort pro Fenster

Der Hauptweg ist `rexon-priv-helper` (polkit-Aktion `org.rexon.session`).

- Wenn Sie zum ersten Mal etwas tun, das Root-Rechte braucht, startet Rexon das
  Hilfsprogramm einmal mit `pkexec`. Die Richtlinie ist `auth_admin` **ohne** „keep“:
  polkit merkt sich das Passwort nicht. Das Hilfsprogramm selbst bleibt aber so lange
  aktiv wie das Fenster, sodass Sie das Passwort einmal pro Fenstersitzung eingeben
  und nicht vor jedem Vorgang.
- Solange es aktiv ist, zeigen die „Einstellungen“ und das Menü im Infobereich
  „Rexon darf das System ändern, bis das Fenster geschlossen wird“ mit einer Schaltfläche
  **„Jetzt entziehen“**.
- Das Recht, das System zu ändern, endet, wenn:
  1. das Rexon-Fenster geschlossen wird (auch beim Minimieren in den
     Infobereich) oder Rexon beendet wird;
  2. 15 Minuten lang keine privilegierte Aktion erfolgt ist;
  3. der Bildschirm gesperrt wird (geprüft über `loginctl`);
  4. der Rechner in den Ruhezustand geht.

  Ein bereits laufender Vorgang wird zu Ende geführt; neue werden abgelehnt, und der
  nächste fragt wieder nach dem Passwort.
- Fenster und Hilfsprogramm sprechen über ein privates Socket-Paar miteinander. Das
  Hilfsprogramm prüft, dass am anderen Ende derselbe Benutzer sitzt, der das Passwort
  bestätigt hat (`PKEXEC_UID`), und das Fenster weigert sich, ein Hilfsprogramm zu
  starten, dessen Datei oder Verzeichnis für jemand anderen als root beschreibbar ist.
- Das Fenster schickt **Vorgänge, keine Befehle**: zum Beispiel „diese Pakete aus der
  Desktop-Tabelle installieren“ oder „diesen Design-Ordner in das Design-Verzeichnis
  des Anmeldebildschirms legen“. Den Befehl baut das Hilfsprogramm selbst, anhand der
  Tabellen, die in seine eigene Programmdatei einkompiliert sind. Kein Argument darf
  mit `-` beginnen oder Shell-Syntax enthalten, und Dateien aus Ihrem Persönlichen
  Ordner werden als bereits geöffnete Dateideskriptoren übergeben, nie als Pfade, die
  root öffnen würde. Zielverzeichnisse sind im Hilfsprogramm als Konstanten festgelegt.
- Der Build des Hilfsprogramms muss zu dem des Fensters passen; nach einer
  Aktualisierung bittet Rexon Sie, das Programm neu zu starten, statt mit einer
  anderen Version zu sprechen.
- Lehnt das Hilfsprogramm einen Vorgang ab, geschieht nichts, und Rexon versucht ihn
  **nicht** erneut über ein einfaches `pkexec`.
- Jeder Vorgang wird im Systemjournal protokolliert (`journalctl -t rexon-priv-helper`).

### Ältere Hilfsprogramme für einzelne Aufgaben

Einige Vorgänge übernimmt das Sitzungs-Hilfsprogramm noch nicht (zum Beispiel
Gentoo-Overlays, das Zurücksetzen von Plasma-Forks, das Zurücksetzen des Plymouth-
oder SDDM-Designs). Sie laufen über vier ältere Hilfsprogramme, jedes mit eigener
polkit-Aktion und der Richtlinie `auth_admin_keep` (polkit merkt sich das Passwort für
diesen Rexon-Prozess einige Minuten lang):

| Hilfsprogramm | Aktion | Zweck |
|---|---|---|
| `rexon-de-helper` | `org.rexon.de-install` | einen Desktop aus Rexons Tabelle installieren |
| `rexon-pkg-helper` | `org.rexon.pkg` | Vorgänge der Paketverwaltung |
| `rexon-stage-helper` | `org.rexon.stage` | Design-Ordner nach `/usr/share` kopieren |
| `rexon-system-helper` | `org.rexon.system-install` | Designs für Anmelde- und Boot-Bildschirm |

Sie verwenden dieselben Erlaubnislisten und dieselbe Liste „niemals entfernen“ wie das
Sitzungs-Hilfsprogramm. Das Paket installiert sie in `/usr/lib`, die Richtlinien in
`/usr/share/polkit-1/actions/`.

**Optional: ganz ohne Passwort.** Der Einrichtungsassistent beim ersten Start bietet
eine polkit-Regel an (`/etc/polkit-1/rules.d/49-rexon-nopasswd.rules`), mit der
Administratoren in einer aktiven lokalen Sitzung Desktops aus Rexons Liste ohne
Passwort installieren können. Sie ist **standardmäßig deaktiviert**, gilt nur für
`org.rexon.de-install`, und das Paket installiert sie nie. Designs für Anmeldung und
Systemstart sowie jede andere Software fragen weiterhin nach dem Passwort. Die
Sitzungsaktion `org.rexon.session` ist nie Teil dieser Regel.

### Was installiert werden kann

Pakete werden nur aus Tabellen installiert, die in Rexon eingebaut sind: Desktops und
ihre Bestandteile, Anmeldemanager, Abhängigkeiten für Video-Hintergründe, Shells,
Conky, Bestandteile der MATE-Leiste, Symbol- und Mauszeigerdesigns, Sets „Wie in einer
Distribution“. Das Fenster nennt die Tabelle; das Hilfsprogramm prüft jeden
Paketnamen gegen seine eigene Kopie dieser Tabelle.

**AUR-Pakete werden nie automatisch installiert.** Jeden AUR-Build starten Sie selbst;
er läuft unter Ihrem Benutzer mit `paru` oder `yay`. Deren `sudo` wird innerhalb von
Rexon durch `rexon-sudo-shim` ersetzt, das keine eigenen Rechte hat: Es reicht nur den
Aufruf von `pacman` an das Sitzungs-Hilfsprogramm weiter. Das Hilfsprogramm
installiert nur Build-Abhängigkeiten, die es in den offiziellen Repositorys gibt, und
nur die Pakete, deren Bau Sie verlangt haben (den Paketnamen liest es aus jedem
gebauten Paket).

Rexon führt niemals ein fremdes Installationsskript als root aus. Das `install.sh`,
das manche Design-Autoren mitliefern, wird ignoriert. Die einzigen fremden Skripte,
die Rexon überhaupt ausführt, sind die Installations- und Deinstallationsskripte von
`.rxn`-Erweiterungspaketen der Typen `desktop-tool` und `plugin`, und diese laufen
unter Ihrem Benutzer.

### Was niemals entfernt wird

- **Der Desktop, in dem Sie angemeldet sind.** Die Schaltfläche ist im Fenster deaktiviert,
  und auch das Hilfsprogramm lehnt ab.
- **Alles, was zum Starten und Verwalten des Systems nötig ist**: Kernel und ihre
  Header, Firmware und Microcode, Bootloader (GRUB, systemd-boot, Limine),
  initramfs-Generatoren (mkinitcpio, dracut, booster), DKMS-Module, Grafiktreiber
  (NVIDIA, Mesa, Vulkan, `xf86-video-*`), `glibc`, `systemd`, `dbus`, `bash`,
  `coreutils`, Paketverwaltungen, `sudo`, `polkit`, `openssl` – und Rexon selbst.
- Wird ein Desktop entfernt, werden seine Abhängigkeiten nur dann entfernt, wenn nichts
  anderes im System sie noch braucht.
- Ein Design für Anmelde- oder Boot-Bildschirm, das eigenen Binärcode mitbringt (zum
  Beispiel ein Plymouth-Design, das auf ein eigenes `.so`-Modul verweist), wird
  abgelehnt, noch bevor nach dem Passwort gefragt wird.
- Auf schreibgeschützten Systemen rührt Rexon die Paketverwaltung nicht an. Unter
  SteamOS werden Desktops als `systemd-sysext`-Abbilder unter `/home/.rexon/sysext`
  gebaut; das Hilfsprogramm dafür liegt in `/var/lib/rexon/bin`, weil `/usr`
  schreibgeschützt ist.

### Rückgängig machen und Wiederherstellung

- **Wechsel des Anmeldemanagers:** Lässt sich der neue Anmeldemanager nicht
  aktivieren, wird der vorherige wiederhergestellt. Außerdem notiert Rexon einen
  Befehl, mit dem sich der vorherige von einer Textkonsole aus zurückholen lässt.
- **Ausfall des Anmeldebildschirms:** Solange Rexon installiert ist, hat jeder
  Anmeldemanager eine systemd-Ergänzung `OnFailure=` (`rexon-login-rescue`), die statt
  eines schwarzen Bildschirms eine Erklärung im Klartext auf der Konsole anzeigt.
- **Erscheinungsbild:** Was Rexon geändert hat, lässt sich mit „Wiederherstellen wie
  zuvor“ rückgängig machen. Das Layout der Leisten, die Applets und die Tastenkürzel
  jedes Desktops lassen sich im Reiter „Desktops“ → „Werkzeuge“ („Leiste sichern“ /
  „Leiste zurückholen“) und unter „Einstellungen“ → „Leistenschutz“ sichern und
  zurückholen. Jeder unterstützte Desktop hat einen Notfall-Menüeintrag
  „Erscheinungsbild des Desktops wiederherstellen“ (`rexon --recover`), der auch dann funktioniert, wenn
  das Rexon-Fenster nicht startet.
- **Sets „Wie in einer Distribution“** merken sich, was sie geändert haben, und lassen
  sich rückgängig machen.
- **Designs für Anmelde- und Boot-Bildschirm** lassen sich auf die Voreinstellung der
  Distribution zurücksetzen.
- **Design-Forks von Plasma** (etwa AeroThemePlasma) lassen sich durch die
  Standardpakete ersetzen, und nach einer Plasma-Aktualisierung, die sie beschädigt,
  kann Rexon Sie einmalig ohne sie anmelden.

Beim Entfernen des Rexon-Pakets werden auch seine Hilfsprogramme, Richtlinien und die
Rettungs-Units für die Anmeldung entfernt (es sind Dateien, die zum Paket gehören).

## Fragen und Antworten

### Kommen sich die Desktops nicht in die Quere? Warum kein Container?

Rexon installiert Desktops als gewöhnliche Pakete aus den Paketquellen Ihrer
Distribution, über deren Paketverwaltung (pacman, apt, dnf, zypper oder
PackageKit), genau so, wie es die Distribution selbst tut. Ein Container passt
nicht zu einem Desktop: Er braucht den Anmeldebildschirm, Grafiktreiber,
systemd-Dienste, polkit, Ton und Netzwerk, und aus einem Container funktioniert
das schlecht oder gar nicht. Außerdem brächte jeder Desktop seine eigene Kopie
von Qt oder GTK mit.

Die Ausnahme ist SteamOS: Dort ist `/usr` schreibgeschützt und wird bei jedem
Systemupdate ersetzt, deshalb werden Desktops als `systemd-sysext`-Abbilder
gebaut.

### Was passiert, wenn Qt oder GTK aktualisiert wird und ein anderer Desktop die alte Version erwartet?

Innerhalb einer Paketquelle kommt das nicht vor: Alle Pakete sind gegen dieselbe
Qt- und GTK-Version gebaut. Ändert sich Qt, baut die Distribution KDE Plasma,
LXQt und den Rest neu und veröffentlicht sie gemeinsam.

Kaputt geht nur ein Update, das halb ankommt: zum Beispiel ist `qt6-base` schon
neu, `qt6-declarative` aber noch alt, und der Anmeldebildschirm bleibt schwarz.
Auf Arch-basierten Systemen prüft Rexon das vor dem Update: Würden Paketgruppen
(Qt-Module, Plasma) bei verschiedenen Versionen landen, warnt es und kann die
Gruppe aus dem pacman-Cache wiederherstellen. Plasma-Theme-Forks aus dem AUR
(zum Beispiel AeroThemePlasma), die nach einem Plasma-Update kaputtgehen, lassen
sich aus Rexon neu bauen.

### Wenn ich GNOME entferne, geht dann mein XFCE kaputt?

Nein. Beim Entfernen eines Desktops:

- lässt Rexon den Desktop, in dem Sie gerade arbeiten, und seine Pakete nicht
  entfernen;
- überspringt es alles, was das System zum Laufen braucht, und einen gemeinsamen
  Anmeldebildschirm (zum Beispiel `lightdm` bei Cinnamon und Xfce);
- behält es jedes Paket, das etwas außerhalb des entfernten Desktops braucht,
  samt seinen Abhängigkeiten, sodass GTK und die XFCE-Bibliotheken bleiben;
- zeigt es eine Liste dessen, was übersprungen wurde, weil andere Desktops es
  brauchen. Ist alles gemeinsam genutzt, entfernt Rexon nichts.

Mehr unter [Was niemals entfernt wird](#was-niemals-entfernt-wird).

### Muss ich das System neu installieren, um einen anderen Desktop auszuprobieren?

Nein. Der neue Desktop wird neben dem aktuellen installiert, der
Anmeldebildschirm bekommt eine weitere Sitzung, und Rexon behält beim Wechsel
Ihre Standardanwendungen. Ein Desktop, der Ihnen nicht gefällt, wird per
Schaltfläche im Reiter „Desktops“ entfernt.

## Übersetzungen

Die Oberfläche wird mit GNU gettext übersetzt: ein Katalog für den Rust-Code und die
QML-Seiten zugleich. Die Vorlage ist [`po/rexon.pot`](po/rexon.pot), jede Sprache ist
eine Datei in [`po/`](po/). Die Basissprache ist Englisch; Übersetzungen gibt es auf
Russisch, Deutsch, vereinfachtem Chinesisch, Französisch, Spanisch, Ukrainisch, Polnisch
und brasilianischem Portugiesisch. Wie man eine Sprache hinzufügt, steht in
[`po/README.md`](po/README.md) – Änderungen am Code sind dafür nicht nötig.

## Danksagungen

Rexons Live-Hintergründe bauen auf der Arbeit anderer auf:

- **[waywallen](https://github.com/hypengw/waywallen)** von hypengw – MIT. Die
  Hintergrund-Engine (ein eigenständiger Dienst); das Rexon-Paket hängt vom
  Paket `waywallen` ab, der Build mit eingebauter Engine liefert ihre offizielle
  Veröffentlichung unverändert aus. Der Reiter „Wallpaper Engine“ verwendet die
  QML-Oberfläche von waywallen mit kleinen Patches, die in
  `data/qt_wallpaper_engine/qml_ui/waywallen/patches/` liegen.
- **[Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine)** –
  GPL-2.0-only. Das waywallen-Plugin, das Szenen- und Web-Hintergründe darstellt. Es
  läuft in eigenen Prozessen, die der waywallen-Dienst startet; Rexon linkt nicht
  dagegen. Das
  Rexon-Paket hängt vom Paket `open-wallpaper-engine` ab; der Build mit eingebauter Engine
  liefert die offizielle Veröffentlichung unverändert aus, zusammen mit dem vollständigen
  Quellcode.
- **[waywallen-display](https://github.com/waywallen/waywallen-display)** – das
  Hintergrundbild-Plugin für KDE Plasma, unverändert ausgeliefert.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** (MIT / Apache-2.0) –
  Flash-Hintergründe; **[QmlMaterial](https://github.com/hypengw/QmlMaterial)** und
  **[QExtra](https://github.com/hypengw/QExtra)** (MIT) – QML-Plugins der
  Hintergrundseite; Modelle von **[Mozilla Translations](https://github.com/mozilla/translations)**
  mit dem Crate `fxtranslate` (MPL-2.0) – Offline-Übersetzung der
  Hintergrundbeschreibungen; **mpv** – der Player für das Startvideo.

Dieselben Danksagungen, mit den Namen der Autoren, gibt es auch im Programm selbst:
Menü ☰ → „Über Rexon“.

Die vollständige Liste der Fremdkomponenten, ihrer Lizenzen und der vorgenommenen
Änderungen steht in [`NOTICE`](NOTICE).

Rexon steht in keiner Verbindung zu Wallpaper Engine, dessen Entwicklern oder Valve
und wird von ihnen weder unterstützt noch gesponsert. „Steam“, „Steam Deck“ und
„SteamOS“ sind Marken der Valve Corporation; alle anderen Produktnamen gehören ihren
jeweiligen Inhabern.

## Lizenz

Rexon steht unter der [Apache License 2.0](LICENSE). Copyright 2026 Wehrwolfmann.

Fremdkomponenten behalten ihre eigenen Lizenzen (siehe [`NOTICE`](NOTICE)); die dort
aufgeführten GPL-Komponenten sind eigenständige Programme, die zusammen mit Rexon
ausgeliefert werden, und fallen nicht unter die Apache License.

„Rexon“ und das Rexon-Logo sind Marken von Wehrwolfmann; die Lizenz gewährt kein
Recht, sie zu verwenden (Apache License 2.0, Abschnitt 6).

## Mitwirken und Sicherheit

Wie man baut, testet und übersetzt, steht in [CONTRIBUTING.md](CONTRIBUTING.md); wie
man Sicherheitslücken vertraulich meldet, in [SECURITY.md](SECURITY.md).
