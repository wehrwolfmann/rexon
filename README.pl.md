[English](README.md) | [Русский](README.ru.md) | [Deutsch](README.de.md) | [简体中文](README.zh-CN.md) | [Français](README.fr.md) | [Español](README.es.md) | [Українська](README.uk.md) | Polski | [Português (Brasil)](README.pt-BR.md)

[![Release](https://img.shields.io/github/v/release/wehrwolfmann/rexon)](https://github.com/wehrwolfmann/rexon/releases/latest) [![CI](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml/badge.svg)](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/wehrwolfmann/rexon)](LICENSE)

# Rexon

![Rexon: tapeta na żywo Wallpaper Engine zastosowana na całym pulpicie](.github/screenshots/live-wallpaper.gif)

[![Pobierz](https://img.shields.io/badge/Pobierz-Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora%20%C2%B7%20openSUSE%20%C2%B7%20Arch%20%C2%B7%20AppImage-2EA043?style=for-the-badge)](#instalacja)

Rexon to darmowy menedżer środowisk graficznych dla Linuksa. W jednym oknie
instaluje, przełącza i usuwa środowiska graficzne, a także stosuje do nich
motywy, rozszerzenia i tapety na żywo – w tym tapety Wallpaper Engine z twojej
biblioteki Steam. Jest też przewidziany dla SteamOS (Steam Deck), gdzie system
jest tylko do odczytu.

Jest dla tych, którzy chcą wypróbować inne środowisko – KDE Plasma, GNOME,
Cinnamon, Hyprland i inne – albo zmienić wygląd obecnego, nie sprawdzając
najpierw, jak w każdym z nich nazywają się pakiety, gdzie leżą pliki
ustawień i katalogi motywów.

Rexon jest napisany w Rust, a interfejs w Qt 6 / QML (przez [cxx-qt](https://github.com/KDAB/cxx-qt)).
Program jest młody: numer wersji to na razie 0.x, a główna platforma rozwoju i
testów to Arch Linux / CachyOS.

⭐ Jeśli Rexon ci się przydał, daj mu gwiazdkę na GitHubie — łatwiej go wtedy znaleźć innym, a ja wiem, że ta praca jest potrzebna.

![Rexon: zastosowanie motywu globalnego MATE – cały pulpit zmienia wygląd](.github/screenshots/global-theme.gif)

<details>
<summary>▶ Karta „Środowiska graficzne” w ruchu</summary>
<img src=".github/screenshots/desktops.gif" alt="Karta „Środowiska graficzne” w ruchu" loading="lazy">
</details>

<details>
<summary>▶ Karta Steam w ruchu</summary>
<img src=".github/screenshots/steam.gif" alt="Karta Steam w ruchu" loading="lazy">
</details>

<table>
  <tr>
    <td><img src=".github/screenshots/desktops.png" alt="Lista środowisk graficznych i szczegóły MATE"></td>
    <td><img src=".github/screenshots/global-themes.png" alt="Rexon: motywy globalne w MATE – najpierw własne motywy środowiska, z prawdziwymi podglądami"></td>
    <td><img src=".github/screenshots/wallpaper-engine.png" alt="Karta Wallpaper Engine z biblioteką tapet na żywo"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/screen-effects.png" alt="Efekty ekranu z podglądami na żywo"></td>
    <td><img src=".github/screenshots/conky.png" alt="Katalog widżetów Conky"></td>
    <td><img src=".github/screenshots/app-style.png" alt="Sekcja „Styl aplikacji”: style Qt z żywymi próbkami elementów sterujących"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/steam.png" alt="Film startowy Steam przy logowaniu do systemu"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## Przewodnik

Przewodnik krok po kroku po wszystkich kartach – „Środowiska graficzne”, „Wygląd”,
„Rozszerzenia”, Wallpaper Engine, Steam i „Ustawienia” – po rosyjsku, angielsku,
niemiecku, chińsku, francusku, hiszpańsku, ukraińsku, polsku i w brazylijskiej
odmianie portugalskiego: [guide/](guide/README.md).

Wersja polska: [Środowiska graficzne](guide/pl/desktops.md) · [Wygląd](guide/pl/appearance.md) · [Rozszerzenia](guide/pl/extensions.md) · [Wallpaper Engine](guide/pl/wallpaper-engine.md) · [Steam](guide/pl/steam.md) · [Ustawienia](guide/pl/settings.md).

## Możliwości

**Środowiska graficzne**

- Instalacja, przełączanie i usuwanie środowisk graficznych: KDE Plasma, GNOME, Cinnamon,
  Xfce, MATE, Budgie, Pantheon, COSMIC, LXQt, Deepin (tylko sesja Treeland,
  eksperymentalnie, w systemach opartych na Arch), Hyprland, Sway, niri, River i Wayfire.
  Przy instalacji można wybrać sesję X11 albo Wayland.
- W Fedorze, openSUSE, Debianie, Ubuntu i Linux Mint środowiska są instalowane
  i usuwane przez PackageKit – tę samą usługę, z której korzysta „Centrum
  aplikacji” – z postępem widocznym w oknie Rexon (w Fedorze – poza środowiskami instalowanymi jako grupy pakietów). Pakiety potrzebne innym
  programom zostają na miejscu, gdy usuwasz środowisko.
- W SteamOS (Steam Deck, Steam Machine) `/usr` jest tylko do odczytu i jest
  zastępowany przy każdej aktualizacji systemu, dlatego Rexon instaluje środowiska
  jako obrazy `systemd-sysext` i nie dotyka menedżera pakietów.
- W „gołych” kompozytorach (Sway, Hyprland, niri, River, Wayfire) Rexon od razu
  instaluje agenta polkit, żeby okna z prośbą o hasło w ogóle się pojawiały,
  a River dostaje blokadę ekranu.
- Nie da się usunąć środowiska, w którym właśnie pracujesz, ani niczego, bez czego
  system się nie uruchomi (zob. [Co Rexon robi z uprawnieniami roota](#co-rexon-robi-z-uprawnieniami-roota)).
- Menedżer logowania: instalacja, włączanie i przełączanie między SDDM, Plasma Login
  Manager, GDM, LightDM, LXDM, COSMIC Greeter i innymi – z zapisanym sposobem
  przywrócenia wszystkiego, jak było.
- Porównanie środowisk obok siebie (zużycie pamięci, biblioteka interfejsu,
  kompozytor, ustawienia domyślne).
- Sprawdzenie bieżącego środowiska (brakujące pakiety, ustawienia) z naprawą
  jednym kliknięciem.
- „Jak w dystrybucji”: gotowy zestaw wyglądu w całości (obecnie SteamOS i Garuda
  Dr460nized) z możliwością przywrócenia poprzedniego wyglądu. Brakujące części
  z AUR Rexon buduje sam, a z zaznaczoną opcją „Włącz przy okazji: tryb gry” – także sesję gier SteamOS.
- Ochrona twoich aplikacji domyślnych (przeglądarka, terminal, przeglądarka obrazów),
  które środowiska lubią resetować przy przełączaniu. Domyślnie włączona.

**Wygląd**

- Ustawienia wyglądu z „Ustawień systemowych” KDE Plasma – w każdym
  obsługiwanym środowisku, z zapisem do jego własnych ustawień: motywy globalne
  (w całości lub częściami, a „Zapisz bieżący wygląd…” zapisuje obecny wygląd
  jako motyw), schematy kolorów z edytorem schematów, kolor akcentu, „Jasny
  i ciemny” – przełączanie jasnego i ciemnego motywu według harmonogramu, styl
  aplikacji, dekoracje okien i przyciski paska tytułu, czcionki i zarządzanie
  czcionkami z grupami czcionek, rozmycie tapety, dźwięki zdarzeń i dźwięki tła.
- Motywy GTK są przenoszone także na aplikacje GTK 4 / libadwaita, jeśli motyw ma
  wersję dla GTK 4, a na kafelkach motywów widać prawdziwe elementy sterujące
  narysowane w tym motywie.
- Motywy GTK, Qt / Kvantum, ikon, kursorów, czcionek, przycisków okien, animacji,
  KDE Plasma, Cinnamon, układów panelu MATE i Deepin – z katalogu OpenDesktop /
  Pling, Cinnamon Spices i AUR (dla pakietów AUR przed instalacją pokazywane są
  oznaki ryzyka).
- Akcje Nemo i Caja (własne pozycje w menu menedżera plików), aplety panelu
  MATE i sekcja „Menu aplikacji” – przycisk menu na panelu dowolnego środowiska.
  Gotowy układ panelu MATE sam doinstalowuje brakujące aplety.
- Kursory Windows (`.cur` / `.ani`) z konwersją do Xcursor.
- Motywy ekranu logowania (SDDM) i ekranu rozruchu (Plymouth); SDDM Rexon potrafi
  zainstalować i ustawić jako domyślny ekran logowania.
- Widżety Conky z podglądem, mapą ekranu, na której rozmieszcza się je myszą,
  paletą kolorów, eksportem do `.rxn` i motywami Conky Studio; w Wayland – przez
  XWayland. Części widżetu mają opisowe nazwy („Czas i system”, „Dyski
  i Wi-Fi”), a jeśli części brakuje jakiegoś programu, Rexon go nazywa
  i instaluje przyciskiem „Zainstaluj”. Skryptów instalacyjnych z widżetów
  Rexon nigdy nie uruchamia.
- Opisy i komentarze ze sklepów są tłumaczone na język interfejsu bezpośrednio
  na komputerze, bez tłumaczy online; modele tłumaczenia pobierane są na żądanie.
- Efekty ekranu (linie skanowania, kineskop, kaseta wideo, taśma filmowa i inne)
  z podglądem na żywo. Rexon włącza je na cały ekran w Hyprland, GNOME i Cinnamon,
  a w KDE Plasma, Pantheon i COSMIC – wbudowany filtr czarno-biały; w innych
  środowiskach sekcja uczciwie mówi, na co pozwala tam kompozytor.
- Kopie zapasowe ustawień środowiska i awaryjna pozycja menu „Przywróć wygląd
  pulpitu” (w każdym obsługiwanym środowisku) na wypadek, gdyby motyw zepsuł pulpit.
- Rozszerzenia GNOME Shell i Cinnamon.

**Tapety HD**

Sekcja „Wygląd” → „Tapety HD” – obrazy na pulpit.

- Dwa sklepy: KDE Store i [Wallhaven](https://wallhaven.cc), a w Arch także zestawy
  tapet z AUR. Wyszukiwanie, sortowanie, w Wallhaven – filtr orientacji ekranu.
  Obraz pobiera się i ustawia jako tło jednym przyciskiem.
- „Wszystkie” – KDE Store i Wallhaven na jednej liście (w Arch – także AUR). Żeby
  było widać, skąd pochodzi obraz, tapety z Wallhaven mają w rogu etykietę
  „Wallhaven”, a pakiety AUR są oznaczone „📦 Zestaw · pakiet systemowy · hasło”.
- Z Wallhaven przychodzą tylko obrazy bezpieczne w pracy (SFW). Komentarze do
  obrazu Wallhaven pokazuje tylko swoim użytkownikom – zobaczysz je, jeśli
  zalogujesz się na swoje konto Wallhaven prosto z karty.
- Duży podgląd pokazuje samą tapetę, a nie rozciągniętą miniaturę: jeśli plik
  to pojedynczy obraz, Rexon go pobiera i otwiera oryginał (na przykład 4K). Przy
  instalacji ten plik nie jest pobierany drugi raz.
- Zestawy tapet z AUR pokazują prawdziwe obrazy. Jeśli tapety są tylko w archiwum
  źródeł (jak w `ubuntu-wallpapers`), jest przycisk „Pokaż obrazy” z rozmiarem
  pobierania: Rexon wyciąga z archiwum do sześciu obrazów i niczego nie
  instaluje. Drugi kadr na karcie zestawu to kolaż 2×2 z innych tapet zestawu.
- Jeśli masz Razer Axon w Wine, jego biblioteka tapet jest kolejnym źródłem
  w tej sekcji. Rexon tylko ją odczytuje.
- Playlista tapet (przycisk „⚙️ Ustawienia” sekcji): filmy, strony internetowe,
  Flash, obrazy z „Tapet HD” i tapety Razer Axon na jednej liście same się
  zmieniają. W wierszach są miniatury, tytuły prac i oznaczenie „Teraz na
  ekranie”; kliknięcie miniatury otwiera duży podgląd. Tapety Wallpaper Engine
  mają własną playlistę – na karcie Wallpaper Engine.

**Rozszerzenia**

- Własne pakiety Rexon `.rxn` (motywy, zestawy tapet, czcionki, narzędzia dla
  pulpitu i moduły): instalacja z pliku lub przez przeciągnięcie do okna,
  włączanie i wyłączanie, usuwanie. Dopóki nic nie jest zainstalowane, na stronie
  jest tylko przycisk „＋ Zainstaluj z pliku” i opis, jak zbudować własny pakiet.
- Motywy Windows są przy instalacji konwertowane dla Linuksa: motywy (`.themepack`,
  `.deskthemepack`, `.theme`, `.msstyles`), kursory (`.cur`, `.ani`, `.inf`,
  `.CurXPTheme`) i ikony (`.ico`, `.icl`, `.7tsp`). Oryginalne pliki Windows –
  motyw ze wszystkimi obrazami, style wizualne, kursory i ikony – są
  przechowywane w pakiecie, więc gdy konwerter się poprawi, wszystko to można
  przekonwertować od nowa – bez ponownego pobierania.
- Jak zrobić własne rozszerzenie, opisuje
  [dokumentacja formatu `.rxn`](docs/rxn-format.md) (po angielsku): budowa
  pakietu, wszystkie typy i miejsca, w które Rexon je instaluje.

**Tapety na żywo**

- Tapety wideo, internetowe i scenowe, w tym kupione przez ciebie w Steam tapety
  Wallpaper Engine. Renderuje je silnik [waywallen](https://github.com/hypengw/waywallen),
  a sceny i tapety internetowe Wallpaper Engine – jego wtyczka
  [Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine).
- Na pulpit tapety wyprowadza [waywallen-display](https://github.com/waywallen/waywallen-display):
  w KDE Plasma – jako wtyczka tapet, w środowiskach X11 (MATE, Cinnamon, Xfce) –
  własnym klientem X11. W kompozytorach w stylu wlroots – Hyprland, Sway, niri –
  tapety trafiają na warstwę layer-shell, a w GNOME i Cinnamon pod Waylandem – przez
  rozszerzenia powłoki.
- Tapety wideo i internetowe spoza Wallpaper Engine wyświetla w X11 własny
  odtwarzacz tapet Rexon. Przyciski wewnątrz tapet da się klikać nawet pod ikonami
  pulpitu.
- Pasuje każdy silnik waywallen: wbudowany w pakiet, z AUR albo z Flathub
  (`org.waywallen.waywallen`).
- Tapety Flash (`.swf`) przez wbudowany odtwarzacz [Ruffle](https://ruffle.rs).
- Filmy z YouTube i podobnych serwisów jako tapety (opcjonalnie, wymaga `yt-dlp`).

**Steam**

- Film startowy po zalogowaniu, jak na Steam Deck – do wyboru spośród filmów
  z twojej biblioteki Steam; filmy kupione w sklepie punktów Steam są na początku
  listy, a karta odtwarza swój film po najechaniu kursorem.
- Twoje tła profilu Steam jako tapety.
- „Gabloty profilu”: Rexon przycina twój obraz (PNG, JPG lub animowany GIF)
  pod gablotę profilu Steam, pokazuje, jak będzie wyglądał profil, i prowadzi
  krok po kroku przez przesyłanie. Sam niczego do Steam nie wysyła.
- „Wygaszacz ekranu” dla Steam Big Picture: pokaz slajdów z grafik ostatnich gier
  i twoich zrzutów ekranu albo odbijające się logo. Rexon umieszcza go w katalogu
  Steam, a włączasz go sam w ustawieniach Steam.

**Ustawienia**

- Język i skórka interfejsu Rexon, ikona w zasobniku systemowym, biblioteka tapet.
- Zapisane kopie paneli, apletów i skrótów klawiszowych każdego środowiska
  (przed instalacją lub przełączeniem Rexon robi je sam), przełącznik ochrony
  aplikacji domyślnych i import motywów Windows.

**Autostart**

- „Uruchamiaj po zalogowaniu” działa w każdym środowisku, także w kompozytorach,
  w których zwykły autostart działa nie zawsze albo wcale (Sway, Hyprland, niri,
  River, labwc, Wayfire): Rexon dopisuje polecenie uruchomienia do ich pliku
  konfiguracyjnego i pilnuje, żeby program nie wystartował dwa razy. Tak samo
  uruchamiane są widżety Conky.
- Po zalogowaniu Rexon sprawdza, czy wszystko uruchomiło się dokładnie raz, naprawia,
  co może, i informuje o reszcie. Niczego nie trzeba konfigurować.
- Przy odinstalowaniu Rexon usuwa swoje wpisy autostartu; widżety Conky nadal
  się uruchamiają.

**Dostępność**

- Każdy przycisk, suwak i kafelek ma nazwę dla czytnika ekranu (Orca) – zarówno
  w pakietach, jak i w AppImage.
- Ramka fokusu pojawia się tylko przy obsłudze z klawiatury, a nie po kliknięciu myszą.
- Okno mieści się także na ekranach 1366×768 i 1280×800.

**Bezpieczeństwo systemu**

- Przed aktualizacją systemu Rexon ostrzega, jeśli aktualizacja zainstaluje
  niespójny zestaw pakietów Qt (przez taką częściową aktualizację ekran logowania
  pozostaje czarny).
- Jeśli ekran logowania mimo to się nie uruchomi, zamiast czarnego ekranu w konsoli
  pojawia się tekstowe wyjaśnienie; ten sam raport wyświetla `rexon doctor`.

## Obsługiwane systemy

| Platforma | Stan |
|---|---|
| Arch Linux, CachyOS i inne dystrybucje oparte na Arch | Główna platforma: tu Rexon jest rozwijany i testowany. Zob. [Instalacja](#instalacja). |
| SteamOS (Steam Deck, Steam Machine) | Środowiska graficzne są instalowane jako obrazy `systemd-sysext`, ponieważ `/usr` jest tylko do odczytu i jest zastępowany przy każdej aktualizacji systemu. |
| Debian testing, Ubuntu 26.04, Fedora 45, openSUSE Tumbleweed | Gotowe pakiety do każdego wydania; CI instaluje je w czystym kontenerze. Zob. [Instalacja](#instalacja). |
| Astra Linux CE, ALT Linux, Simply Linux, ROSA, RED OS, Calculate Linux | Rexon zna specyfikę każdego z tych systemów i instaluje środowiska z ich repozytoriów. W Astra Linux SE zamknięte środowisko programowe blokuje instalację niepodpisanych pakietów, a bez niego standardowe repozytoria mają tylko Fly – potrzebne są repozytoria Debiana. Repozytoria OSnova są zamknięte, więc Rexon nie instaluje tam środowisk. W maszynach wirtualnych jeszcze nie przetestowano. |
| Gentoo, Alpine, Void, Solus | Rexon wie, jak instalować programy w tych systemach, ale jest to mniej przetestowane. Spróbuj AppImage. |
| NixOS | Rexon nie instaluje środowisk sam, tylko podaje fragment do `configuration.nix`. |

Wszystko jest budowane dla x86_64. Pakiety deb, rpm i Arch wymagają Qt 6.9 lub
nowszego; AppImage ma własne Qt i nadaje się do starszych systemów – na przykład
do Debiana 13, Ubuntu 24.04 i Linux Mint 22.

## Instalacja

[![Debian testing](https://img.shields.io/badge/Debian_testing-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu_26.04-.deb-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Fedora 45](https://img.shields.io/badge/Fedora_45-.rpm-51A2DA?style=for-the-badge&logo=fedora&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![openSUSE Tumbleweed](https://img.shields.io/badge/openSUSE_Tumbleweed-.rpm-73BA25?style=for-the-badge&logo=opensuse&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Arch Linux / CachyOS](https://img.shields.io/badge/Arch_Linux_%7C_CachyOS-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/rexon)
[![AppImage](https://img.shields.io/badge/Inne_systemy-AppImage-4B5563?style=for-the-badge&logo=appimage&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)

Przyciski prowadzą do strony najnowszego wydania (przycisk Arch – do strony pakietu
w AUR): pobierz plik dla swojego systemu i wykonaj polecenie w katalogu, w którym
został zapisany. Pakiety dla Debiana, Ubuntu, Fedory i openSUSE mają już wbudowany
silnik tapet na żywo (`waywallen` i Open Wallpaper Engine). W Arch Rexon instaluje
się z AUR razem z silnikiem – polecenie poniżej.

**Który plik pobrać**

| System | Plik |
|---|---|
| Arch Linux, CachyOS i inne systemy oparte na Arch (silnik pochodzi z AUR, polecenie poniżej) | `rexon-*-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_*+forky_amd64.deb` |
| Ubuntu 26.04 i jego oficjalne odmiany (Kubuntu, Xubuntu itd.) | `rexon_*+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-*.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-*.tw.x86_64.rpm` |
| Debian 13, Ubuntu 24.04, Linux Mint 22 i każdy inny system | `Rexon-*-x86_64.AppImage` |
| Komputery ARM64 (aarch64), jeśli wydanie zawiera plik dla Twojej architektury | `Rexon-*-aarch64.AppImage` |

Pakiet pasuje tylko do tego wydania systemu, dla którego został zbudowany: każdy jest budowany z Qt tego wydania. Dlatego pakiet dla Debian testing nie zainstaluje się w Debianie 13.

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

**Arch Linux / CachyOS** – Rexon jest w [AUR](https://aur.archlinux.org/packages/rexon).
Pomocnik AUR (`paru`, `yay` lub dowolny inny) zainstaluje go razem z silnikiem:

```sh
paru -S rexon
```

Jeśli używasz Rexona na Archu, zagłosuj na [pakiet w AUR](https://aur.archlinux.org/packages/rexon) — na podstawie głosów trafia do gotowych repozytoriów, takich jak Chaotic-AUR.

Można też zainstalować plik z wydania – wtedy silnik z AUR instaluje się osobno:

```sh
paru -S waywallen open-wallpaper-engine
sudo pacman -U ./rexon-*-x86_64.pkg.tar.zst
```

Jeśli masz zainstalowany `waywallen-bin`, Rexon z nim działa, ale `rexon`
i `open-wallpaper-engine` z AUR się z nim nie zainstalują: wymagają `waywallen`
z numerem wersji, a `waywallen-bin` go nie deklaruje. W takim przypadku zastąp
`waywallen-bin` pakietem `waywallen`. W Plasma wtyczkę tapet `plasma-wallpaper-waywallen`
Rexon instaluje sam. Najświeższy kod z `main` – pakiet `rexon-git`, zob.
[Budowanie ze źródeł](#budowanie-ze-źródeł).

**Inne systemy – AppImage**

```sh
chmod +x Rexon-*-x86_64.AppImage
./Rexon-*-x86_64.AppImage
```

Do aktualizacji AppImage używaj AppImageUpdate lub Gear Lever. Czytnik ekranu
(na przykład Orca) działa zarówno z pakietami, jak i z AppImage.

**Sprawdzenie pliku.** Wydanie zawiera jeden plik `SHA256SUMS` dla wszystkich plików;
pobierz go do tego samego katalogu i wykonaj `sha256sum -c SHA256SUMS --ignore-missing`
– dla każdego pobranego pliku odpowiedź powinna brzmieć `OK`. Znacznik wydania jest podpisany kluczem
`B4505C7C7841ECC12D7A0E9D0083083C32159A72`.

## Budowanie ze źródeł

W Arch Linux / CachyOS zainstaluj zależności budowania (lista powtarza
`makedepends` i `depends` z [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD)):

```sh
sudo pacman -S --needed base-devel git rust protobuf gettext \
    qt6-base qt6-declarative qt6-websockets qt6-multimedia qt6-svg qt6-webengine \
    qt6-grpc qt6-shadertools layer-shell-qt wayland libglvnd mpv alsa-lib \
    vulkan-icd-loader openssl polkit pacman-contrib cmake ninja \
    jre-openjdk-headless
```

Java jest potrzebna tylko przy budowaniu: odtwarzacz Flash kompiluje nią swoje
klasy ActionScript.

Następnie zbuduj. Wszystkie polecenia cargo uruchamia się z katalogu `rust/`:

```sh
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/rust
cargo build-app       # rdzeń + okno + jego biblioteki QML (release)
cargo build-splash    # odtwarzacz filmu startowego przy logowaniu (celowo osobno)
cargo test-core       # testy rdzenia, Qt nie jest potrzebne
```

> **Nie używaj samego `cargo build --release`.** W przestrzeni roboczej ustawiono
> `default-members = ["rexon-core"]`, aby testy rdzenia nie wymagały Qt, dlatego
> zwykłe `cargo build` buduje tylko rdzeń. Powyższe aliasy są zdefiniowane w
> [`rust/.cargo/config.toml`](rust/.cargo/config.toml) (pokazuje je `cargo --list`)
> i działają tylko wtedy, gdy cargo jest uruchomione z `rust/`.

Karta Wallpaper Engine potrzebuje jeszcze trzech modułów QML budowanych przez CMake.
Skrypty w `tools/` umieszczają je w `~/.local/share/rexon/qml_modules`:

```sh
tools/build_qml_material.sh
tools/build_qml_control.sh
tools/build_qml_qextra.sh    # wymaga lito >= 0.8.11, clang, lld (AUR: lito lub lito-bin)
```

Pakiet wydania dla Arch Linux / CachyOS można też zbudować samodzielnie:
[`packaging/rexon/`](packaging/rexon/) jest budowany z podpisanego znacznika
wydania, a `makepkg` sprawdza jego podpis kluczem podanym wyżej. Zaimportuj klucz
raz i zbuduj (`lito` jest potrzebne tylko przy budowaniu):

```sh
curl -s https://github.com/wehrwolfmann.gpg | gpg --import
paru -S waywallen open-wallpaper-engine lito
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/packaging/rexon
makepkg -si
```

Bez pomocnika AUR zbuduj każdy z trzech tak samo, `waywallen` przed
`open-wallpaper-engine`:
`git clone https://aur.archlinux.org/<nazwa>.git && cd <nazwa> && makepkg -si`.

Aby dostać wszystko naraz – moduły, uprzywilejowanych pomocników i ich
polityki polkit – lepiej zbuduj pakiet (pakiety silnika z góry są potrzebne i tu):

```sh
cd packaging/aur
makepkg -si
```

## Uruchamianie

Z drzewa źródeł:

```sh
rust/target/release/rexon-main-window
```

Po instalacji z pakietu polecenie to `rexon`. Przydatne opcje:

- `rexon --tray` – uruchomienie w zasobniku systemowym, bez okna;
- `rexon --page=<name>` – otwarcie wybranej strony;
- `rexon doctor` – raport o ekranie logowania i sesji, bez Qt (przydaje się
  w konsoli tekstowej).

Aby uruchomić Rexon w innym języku, ustaw `LANGUAGE`, na przykład
`LANGUAGE=de rust/target/release/rexon-main-window`, albo wybierz język
w „Ustawieniach”.

Przy uruchomieniu z drzewa źródeł uprzywilejowani pomocnicy nie są zainstalowani,
dlatego zmiany systemowe idą przez zwykły `pkexec` i hasło jest pytane
za każdym razem.

## Co Rexon robi z uprawnieniami roota

Sam Rexon zawsze działa jako twój użytkownik. Wszystko, co wymaga roota, przechodzi
przez niewielki zestaw programów pomocniczych: są uruchamiane przez `pkexec` w ramach
nazwanych akcji polkit i wykonują tylko operacje z zamkniętej listy.
Ta sekcja dokładnie opisuje, czym są ci pomocnicy i czego odmawiają.

Wyjątkiem są Fedora, openSUSE, Debian, Ubuntu i Linux Mint: jeśli w systemie
działa usługa PackageKit, to ona instaluje i usuwa środowiska, powłoki
i menedżery logowania, a o hasło pyta polkit w ramach własnej akcji PackageKit,
a nie pomocnicy Rexon. Najpierw Rexon wykonuje operację próbnie, bez hasła, i jeśli
usunęłaby ona inne pakiety, odmawia jeszcze przed zapytaniem o hasło. Grup pakietów
Fedory (na przykład `@kde-desktop-environment`) PackageKit nie potrafi instalować –
takie środowiska idą dawną drogą, przez pomocników.

### Pomocnik sesji: jedno hasło na okno

Główna ścieżka to `rexon-priv-helper` (akcja polkit `org.rexon.session`).

- Gdy po raz pierwszy robisz coś, co wymaga roota, Rexon jednorazowo uruchamia
  pomocnika przez `pkexec`. Polityka to `auth_admin` **bez** „keep”: polkit nie
  zapamiętuje hasła. Za to sam pomocnik działa, dopóki okno jest otwarte, więc hasło
  wpisuje się raz na sesję okna, a nie przed każdą operacją.
- Dopóki pomocnik działa, w „Ustawieniach” i w menu zasobnika widać napis
  „Rexon może zmieniać system do zamknięcia okna” i przycisk
  **„Odbierz uprawnienia teraz”**.
- Prawo do zmieniania systemu znika, gdy:
  1. okno Rexon zostanie zamknięte (także zminimalizowane do zasobnika) albo Rexon się zakończy;
  2. przez 15 minut nie było żadnej uprzywilejowanej akcji;
  3. ekran zostanie zablokowany (sprawdzane przez `loginctl`);
  4. komputer przejdzie w stan uśpienia.

  Trwająca operacja zostaje dokończona, nowe są odrzucane, a następna znowu
  zapyta o hasło.
- Okno i pomocnik komunikują się przez zamkniętą parę gniazd. Pomocnik sprawdza, czy
  po drugiej stronie jest ten sam użytkownik, który potwierdził hasło (`PKEXEC_UID`),
  a okno odmawia uruchomienia pomocnika, jeśli jego plik lub katalog jest zapisywalny
  dla kogokolwiek poza rootem.
- Okno przekazuje **operacje, a nie polecenia**: na przykład „zainstaluj te pakiety
  z tabeli środowisk” albo „umieść ten katalog motywu w katalogu motywów ekranu logowania”.
  Polecenie pomocnik buduje sam – na podstawie tabel wbudowanych w jego własny plik
  wykonywalny. Żaden argument nie może zaczynać się od `-` ani zawierać składni
  powłoki, a pliki z twojego katalogu domowego są przekazywane jako już otwarte
  deskryptory plików, a nie ścieżki, które otwierałby root. Katalogi docelowe
  są w pomocniku zapisane jako stałe.
- Wersja pomocnika musi odpowiadać wersji okna: po aktualizacji Rexon
  poprosi o ponowne uruchomienie, zamiast komunikować się z inną wersją.
- Jeśli pomocnik odrzucił operację, nic nie jest robione, a Rexon **nie** próbuje
  powtórzyć jej przez zwykły `pkexec`.
- Każda operacja jest zapisywana w dzienniku systemowym (`journalctl -t rexon-priv-helper`).

### Dawni pomocnicy do osobnych zadań

Niektórych operacji pomocnik sesji jeszcze nie wykonuje (na przykład nakładek Gentoo,
resetu forków Plasma, resetu motywu Plymouth lub SDDM). Idą one przez czterech dawnych
pomocników, z których każdy ma własną akcję polkit i politykę `auth_admin_keep` (polkit
przez kilka minut pamięta hasło dla tego procesu Rexon):

| Pomocnik | Akcja | Przeznaczenie |
|---|---|---|
| `rexon-de-helper` | `org.rexon.de-install` | instalacja środowiska z tabeli Rexon |
| `rexon-pkg-helper` | `org.rexon.pkg` | operacje menedżera pakietów |
| `rexon-stage-helper` | `org.rexon.stage` | kopiowanie katalogów motywów do `/usr/share` |
| `rexon-system-helper` | `org.rexon.system-install` | motywy ekranu logowania i ekranu rozruchu |

Mają te same listy dozwolonych operacji i tę samą listę „nigdy nie usuwaj”, co
pomocnik sesji. Pakiet instaluje ich w `/usr/lib`, a polityki – w
`/usr/share/polkit-1/actions/`.

**Opcjonalnie: całkiem bez hasła.** Kreator pierwszego uruchomienia proponuje regułę polkit
(`/etc/polkit-1/rules.d/49-rexon-nopasswd.rules`), która pozwala
administratorom w aktywnej sesji lokalnej instalować środowiska z listy
Rexon bez hasła. Jest ona **domyślnie wyłączona**, dotyczy tylko
`org.rexon.de-install`, a pakiet nigdy jej nie instaluje. Motywy logowania i
rozruchu oraz wszelkie inne programy nadal pytają o hasło. Akcja sesji
`org.rexon.session` nigdy nie wchodzi w zakres tej reguły.

### Co można zainstalować

Pakiety są instalowane tylko z tabel wbudowanych w Rexon: środowiska i ich części,
menedżery logowania, zależności tapet wideo, powłoki, Conky, części panelu MATE, motywy
ikon i kursorów, zestawy „Jak w dystrybucji”. Okno podaje nazwę tabeli, a pomocnik
sprawdza każdą nazwę pakietu ze swoją kopią tej tabeli.

**Pakiety AUR nigdy nie są instalowane automatycznie.** Każde budowanie z AUR
uruchamiasz sam; odbywa się ono jako twój użytkownik przez `paru` lub `yay`. Ich `sudo`
wewnątrz Rexon jest zastępowane przez `rexon-sudo-shim`, który nie ma własnych uprawnień:
tylko przekazuje wywołanie `pacman` pomocnikowi sesji. Pomocnik instaluje tylko te
zależności budowania, które są w oficjalnych repozytoriach, i tylko te pakiety, o których
zbudowanie prosisz (nazwę pakietu odczytuje z każdego zbudowanego pakietu).

Rexon nigdy nie uruchamia jako root zewnętrznych skryptów instalacyjnych. `install.sh`,
który dołączają niektórzy autorzy motywów, jest ignorowany. Jedyne zewnętrzne
skrypty, jakie Rexon w ogóle uruchamia, to skrypty instalacji i usuwania pakietów
rozszerzeń `.rxn` typów `desktop-tool` i `plugin`, i są one wykonywane jako twój
użytkownik.

### Czego nigdy się nie usuwa

- **Środowiska, w którym właśnie pracujesz.** Przycisk w oknie jest nieaktywny,
  a pomocnik też odmówi.
- **Wszystkiego, co jest potrzebne do uruchomienia systemu i zarządzania nim**: jąder i ich
  nagłówków, firmware'u i mikrokodu, programów rozruchowych (GRUB, systemd-boot, Limine),
  generatorów initramfs (mkinitcpio, dracut, booster), modułów DKMS, sterowników graficznych
  (NVIDIA, Mesa, Vulkan, `xf86-video-*`), `glibc`, `systemd`, `dbus`, `bash`,
  `coreutils`, menedżerów pakietów, `sudo`, `polkit`, `openssl` – i samego Rexon.
- Przy usuwaniu środowiska jego zależności są usuwane tylko wtedy, gdy nic
  innego w systemie ich już nie potrzebuje.
- Motyw ekranu logowania lub ekranu rozruchu, który zawiera własny kod binarny
  (na przykład motyw Plymouth wskazujący na własny moduł `.so`), jest odrzucany jeszcze
  przed zapytaniem o hasło.
- W systemach tylko do odczytu Rexon nie dotyka menedżera pakietów. W SteamOS
  środowiska są budowane jako obrazy `systemd-sysext` w `/home/.rexon/sysext`, a
  pomocnik do tego leży w `/var/lib/rexon/bin`, ponieważ `/usr` jest
  tylko do odczytu.

### Cofanie i przywracanie

- **Zmiana menedżera logowania:** jeśli nowego menedżera logowania nie udało się włączyć,
  przywracany jest poprzedni. Ponadto Rexon zapisuje polecenie, którym można przywrócić
  poprzedni z konsoli tekstowej.
- **Awaria ekranu logowania:** dopóki Rexon jest zainstalowany, każdy menedżer logowania
  ma dodatek systemd `OnFailure=` (`rexon-login-rescue`), który zamiast czarnego
  ekranu pokazuje w konsoli wyjaśnienie zwykłym tekstem.
- **Wygląd:** to, co zmienił Rexon, cofa się przyciskiem „Przywróć poprzedni stan”.
  Układ paneli, aplety i skróty klawiszowe dowolnego środowiska można zapisać
  i przywrócić na karcie „Środowiska graficzne” → „Narzędzia” („Zapisz panel” /
  „Przywróć panel”) oraz w „Ustawieniach” → „Ochrona panelu”. W każdym
  obsługiwanym środowisku jest awaryjna pozycja menu „Przywróć wygląd pulpitu”
  (`rexon --recover`), która działa, nawet jeśli okno Rexon się nie uruchamia.
- **Zestawy „Jak w dystrybucji”** zapamiętują, co zmieniły, i można je wycofać.
- **Motywy ekranu logowania i ekranu rozruchu** można zresetować do domyślnych dla
  dystrybucji.
- **Tematyczne forki Plasma** (na przykład AeroThemePlasma) można zastąpić
  zwykłymi pakietami, a po aktualizacji Plasma, która je psuje, Rexon może jednorazowo
  wpuścić cię do systemu bez nich.

Przy usuwaniu pakietu Rexon usuwane są także jego pomocnicy, polityki i jednostki
ratunkowe logowania (to pliki należące do pakietu).

## Pytania i odpowiedzi

### Czy środowiska nie będą sobie przeszkadzać? Dlaczego nie w kontenerze?

Rexon instaluje środowiska zwykłymi pakietami z repozytoriów Twojej dystrybucji,
przez jej menedżer pakietów (pacman, apt, dnf, zypper albo PackageKit), tak samo
jak robi to sama dystrybucja. Kontener nie nadaje się dla środowiska
graficznego: potrzebuje ono ekranu logowania, sterowników karty graficznej,
usług systemd, polkit, dźwięku i sieci, a z kontenera działa to słabo albo
wcale. Do tego każde środowisko ciągnęłoby własną kopię Qt lub GTK.

Wyjątkiem jest SteamOS: tam `/usr` jest tylko do odczytu i jest zastępowany przy
każdej aktualizacji systemu, dlatego środowiska są budowane jako obrazy
`systemd-sysext`.

### Co się stanie, gdy Qt lub GTK się zaktualizuje, a inne środowisko wymaga starszej wersji?

W obrębie jednego repozytorium tak się nie zdarza: wszystkie pakiety są
zbudowane z tą samą wersją Qt i GTK. Gdy Qt się zmienia, dystrybucja przebudowuje
KDE Plasma, LXQt i resztę i wydaje je razem.

Psuje się tylko aktualizacja, która przyszła w połowie: na przykład `qt6-base`
jest już nowy, a `qt6-declarative` jeszcze stary, i ekran logowania pokazuje
czarny ekran. Na systemach opartych na Archu Rexon sprawdza to przed
aktualizacją: jeśli zestawy pakietów (moduły Qt, Plasma) rozjechałyby się
wersjami, ostrzega i potrafi przywrócić zestaw z pamięci podręcznej pacmana.
Forki motywów Plasmy z AUR (na przykład AeroThemePlasma), które psują się po
aktualizacji Plasmy, można przebudować z poziomu Rexon.

### Jeśli usunę GNOME, czy mój XFCE się zepsuje?

Nie. Przy usuwaniu środowiska Rexon:

- nie pozwala usunąć środowiska, w którym właśnie pracujesz, ani jego pakietów;
- pomija wszystko, czego system potrzebuje do działania, i wspólny ekran
  logowania (na przykład `lightdm` dla Cinnamon i Xfce);
- zostawia każdy pakiet, którego potrzebuje coś spoza usuwanego środowiska,
  razem z jego zależnościami, więc GTK i biblioteki XFCE zostają;
- pokazuje listę tego, co pominięto, bo potrzebują tego inne środowiska. Jeśli
  wszystko okaże się wspólne, Rexon niczego nie usuwa.

Więcej w sekcji [Czego nigdy się nie usuwa](#czego-nigdy-się-nie-usuwa).

### Czy trzeba przeinstalować system, żeby wypróbować inne środowisko?

Nie. Nowe środowisko instaluje się obok obecnego, na ekranie logowania pojawia
się kolejna sesja, a Rexon przy przełączaniu zachowuje Twoje domyślne aplikacje.
Środowisko, które Ci się nie spodobało, usuwa się przyciskiem na karcie
**Środowiska graficzne**.

## Tłumaczenia

Interfejs jest tłumaczony przez GNU gettext: jeden katalog zarówno dla kodu w Rust, jak i dla
stron QML. Szablon to [`po/rexon.pot`](po/rexon.pot), każdy język to jeden plik w
[`po/`](po/). Językiem bazowym jest angielski; są tłumaczenia na rosyjski, niemiecki,
chiński uproszczony, francuski, hiszpański, ukraiński, polski i portugalski
(brazylijski). Jak
dodać język, opisano w [`po/README.md`](po/README.md); nie trzeba zmieniać kodu.

## Podziękowania

Tapety na żywo w Rexon są zbudowane na cudzej pracy:

- **[waywallen](https://github.com/hypengw/waywallen)** od hypengw – MIT. Silnik
  tapet (osobna usługa); pakiet Rexon zależy od pakietu
  `waywallen`, a wersja z wbudowanym silnikiem dostarcza jego oficjalne wydanie bez zmian.
  Karta Wallpaper Engine używa interfejsu QML waywallen z niewielkimi poprawkami,
  które leżą w `data/qt_wallpaper_engine/qml_ui/waywallen/patches/`.
- **[Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine)** –
  GPL-2.0-only. Wtyczka waywallen, która renderuje tapety scenowe i internetowe. Działa
  w osobnych procesach uruchamianych przez usługę waywallen; Rexon nie jest z nią
  konsolidowany. Pakiet Rexon
  zależy od pakietu `open-wallpaper-engine`; wersja z wbudowanym silnikiem dostarcza
  oficjalne wydanie bez zmian wraz z pełnym kodem źródłowym.
- **[waywallen-display](https://github.com/waywallen/waywallen-display)** – wtyczka
  tapet dla KDE Plasma, dostarczana bez zmian.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** (MIT / Apache-2.0) – tapety Flash;
  **[QmlMaterial](https://github.com/hypengw/QmlMaterial)** i
  **[QExtra](https://github.com/hypengw/QExtra)** (MIT) – moduły QML strony tapet;
  modele **[Mozilla Translations](https://github.com/mozilla/translations)** z
  crate'em `fxtranslate` (MPL-2.0) – tłumaczenie opisów tapet bez internetu;
  **mpv** – odtwarzacz filmu startowego.

Te same podziękowania, z nazwiskami autorów, są także w samym programie: menu ☰ →
„O programie”.

Pełna lista komponentów zewnętrznych, ich licencji i tego, co w nich zmieniono, znajduje się
w pliku [`NOTICE`](NOTICE).

Rexon nie jest powiązany z Wallpaper Engine, jego twórcami ani Valve, nie jest przez nich
zatwierdzony ani sponsorowany. „Steam”, „Steam Deck” i „SteamOS” są znakami towarowymi Valve
Corporation; wszystkie pozostałe nazwy produktów należą do ich właścicieli.

## Licencja

Rexon jest rozpowszechniany na [licencji Apache 2.0](LICENSE). Copyright 2026
Wehrwolfmann.

Komponenty zewnętrzne zachowują własne licencje (zob. [`NOTICE`](NOTICE));
wymienione tam komponenty na GPL to osobne programy dostarczane
razem z Rexon i licencja Apache ich nie obejmuje.

„Rexon” i logo Rexon są znakami towarowymi Wehrwolfmann; licencja nie daje prawa
do ich używania (Apache License 2.0, sekcja 6).

## Udział i bezpieczeństwo

Jak budować, testować i tłumaczyć – w [CONTRIBUTING.md](CONTRIBUTING.md); jak
poufnie zgłosić lukę w zabezpieczeniach – w [SECURITY.md](SECURITY.md).
