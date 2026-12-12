[English](../en/desktops.md) | [Русский](../ru/desktops.md) | [Deutsch](../de/desktops.md) | [简体中文](../zh-CN/desktops.md) | [Français](../fr/desktops.md) | [Español](../es/desktops.md) | [Українська](../uk/desktops.md) | Polski | [Português (Brasil)](../pt-BR/desktops.md)

# Środowiska graficzne

Na tej karcie instalujesz, przełączasz i usuwasz środowiska graficzne. Możesz
tu też sprawdzić, czy w twoim środowisku niczego nie brakuje, porównać
środowiska ze sobą i jednym kliknięciem upodobnić środowisko do znanej
dystrybucji.

![Karta „Środowiska graficzne”: lista po lewej, „Jak w dystrybucji” i „Narzędzia” pośrodku, karta środowiska po prawej](../images/desktops-overview.png)

## Co jest na karcie

**Lista środowisk (po lewej).** Środowiska są podzielone na grupy: „Klasyczne”
(Cinnamon, XFCE, MATE, GNOME, KDE Plasma, Budgie, Pantheon, Deepin, COSMIC,
LXQt), „Kafelkowe” (Hyprland, niri, Sway, River) i „Kompozytory z efektami”
(Wayfire). Jeśli środowiska nie da się zainstalować w twojej dystrybucji,
lista mówi o tym wprost.

**Karta środowiska (po prawej)** – wszystko o wybranym środowisku:

- zrzuty ekranu (strzałki przewijają, lupa lub kliknięcie obrazka otwiera
  go na pełnym ekranie);
- stan: „Zainstalowane”, „Niezainstalowane”, „Bieżące środowisko”;
- krótki opis i cztery oceny: „Pamięć” (ile zajmuje zaraz po zalogowaniu),
  „Procesor”, „Konfiguracja” i „Gry”;
- ile pakietów środowiska jest już zainstalowanych, których brakuje i dla
  których są aktualizacje;
- zainstalowana wersja i, jeśli jest, nowsza z repozytoriów;
- przyciski działań:
  - **📦 Zainstaluj** – przy środowisku, którego jeszcze nie ma;
  - **🔄 Przełącz** – wyloguj się i zaloguj do tego środowiska;
  - **🔧 Sprawdź / napraw** – znajdź i doinstaluj brakujące pakiety;
  - **🗑️ Usuń** – usuń środowisko. Bieżące środowisko nie ma tego przycisku;
  - **➕ Dodaj wersję Wayland** – przy zainstalowanym środowisku, które
    działa zarówno w X11, jak i w Wayland, jeśli wersji Wayland jeszcze nie ma.
- przy Hyprland, niri i Sway – blok **„Powłoki”**: gotowe panele z menu
  uruchamiania i powiadomieniami (Noctalia, DankMaterialShell). Można je
  zainstalować, zalogować się z nimi albo je usunąć.

**🎨 Jak w dystrybucji (pośrodku).** Gotowy wygląd znanej dystrybucji
w całości: obecnie „Jak w SteamOS” i „Jak w Garuda Linux (Dr460nized)”.
Przy zastosowanym wyglądzie pojawia się przycisk **↩️ Przywróć poprzedni stan**.

**🧰 Narzędzia (pod spodem):**

- **⚔️ Porównanie środowisk** – tabela wszystkich środowisk obok siebie;
- **🔧 Sprawdź moje środowisko** – to samo co „Sprawdź / napraw”, ale dla
  środowiska, w którym właśnie pracujesz;
- **🛟 Zapisz panel** i **↩️ Przywróć panel** – kopia panelu, apletów
  i skrótów klawiszowych środowiska, w którym pracujesz, na wypadek gdyby
  eksperymenty z motywami go zepsuły. „Przywróć panel” przywraca ostatnią
  kopię; wszystkie kopie są w **Ustawienia → 🛡️ Ochrona panelu**.

![Karta zainstalowanego środowiska z przyciskami „Przełącz”, „Sprawdź / napraw” i „Usuń”](../images/desktops-installed.png)

## Jak to zrobić

### Zainstalować środowisko graficzne

1. Wybierz środowisko z listy po lewej.
2. Kliknij **📦 Zainstaluj**.
3. W oknie „Zainstalować?” sprawdź, co zostanie zainstalowane. Jeśli
   środowisko ma wybór „Jak będzie działać środowisko”, wybierz wariant
   (zobacz niżej).
4. Potwierdź i wpisz hasło administratora, gdy system o nie poprosi.
5. Gdy pojawi się „Instalacja zakończona”, wyloguj się i wybierz nowe
   środowisko na ekranie logowania. Jeśli środowisko wymaga ponownego
   uruchomienia komputera, Rexon napisze o tym w tym samym oknie.

### Wybrać X11 lub Wayland

Cinnamon, XFCE, MATE i LXQt mają dwa warianty działania. Wybór pojawia się
od razu w oknie „Zainstalować?”, w wierszu „Jak będzie działać środowisko”:

- **X11 – sprawdzony** – tak środowisko działa od lat, wszystkie programy
  i ustawienia zachowują się jak należy;
- **Wayland – nowszy** – obraz jest płynniejszy i ostrzejszy na ekranach
  o wysokiej rozdzielczości. W niektórych środowiskach jest jeszcze
  eksperymentalny: część programów, apletów panelu i ustawień może nie
  działać;
- **Wayland – eksperymentalny, z AUR** – tak oznaczony jest Wayland w MATE:
  budowany jest z AUR na twoim komputerze, a Rexon ostrzega o tym od razu
  w oknie.

Zalecany wariant jest oznaczony „(zalecane)”. Jeśli wybierzesz Wayland,
wariant X11 też zostanie – na ekranie logowania będą oba. Na koniec Rexon
podpowie, którą sesję wybrać przy logowaniu. Wersję Wayland można dodać też
później – przyciskiem **➕ Dodaj wersję Wayland** na karcie.

### Przełączyć się na inne środowisko

1. Wybierz zainstalowane środowisko z listy.
2. Kliknij **🔄 Przełącz**.
3. Zapisz otwarte dokumenty i potwierdź. Rexon zapisze kopię ustawień
   bieżącego środowiska i zakończy sesję.
4. Na ekranie logowania wybierz nowe środowisko.

### Usunąć środowisko graficzne

1. Wybierz środowisko i kliknij **🗑️ Usuń**.
2. W oknie „Usunąć?” Rexon pokaże, które środowisko jest teraz bieżące –
   nic mu się nie stanie. Potwierdź i wpisz hasło.

Nie można usunąć:

- **bieżącego środowiska** – inaczej po następnym zalogowaniu zobaczysz
  czarny ekran. Najpierw przełącz się na inne środowisko, zaloguj się do
  niego i dopiero wtedy usuwaj;
- **ostatniego zainstalowanego środowiska** – najpierw zainstaluj inne.

Pakiety wspólne z innymi programami zostają: usuwane jest tylko to, czego
nic więcej nie potrzebuje.

### Sprawdzić i naprawić środowisko

Jeśli środowisko zachowuje się dziwnie (zniknął panel, nie otwierają się
ustawienia), kliknij **🔧 Sprawdź moje środowisko** w „Narzędziach” albo
**🔧 Sprawdź / napraw** na karcie dowolnego zainstalowanego środowiska.
Rexon porówna listę pakietów środowiska i doinstaluje brakujące. Jeśli karta
już pokazuje „Brakuje pakietów”, ten przycisk je zainstaluje.

### Porównać środowiska

Kliknij **⚔️ Porównanie środowisk**. Otworzy się tabela „Wszystkie
środowiska”: pamięć, obciążenie procesora, na czym zbudowane jest
środowisko i co rysuje okna. Wiersz można rozwinąć. Przyciski „Szybkie
pary” pokazują obok siebie częste porównania (np. XFCE ↔ KDE). Powrót –
przyciskiem **← Środowiska graficzne**.

![Porównanie środowisk](../images/desktops-compare.png)

### Upodobnić środowisko do dystrybucji

1. W bloku **🎨 Jak w dystrybucji** kliknij **Zastosuj** przy wybranym
   wyglądzie.
2. Rexon sprawdzi, co jest do tego potrzebne, i pokaże okno: co się zmieni,
   co w twoim środowisku zostanie zastosowane tylko częściowo, a co wcale.
   Przy wyglądzie SteamOS można wybrać styl i w razie potrzeby włączyć tryb
   gry.
3. Kliknij **Zastosuj**. Jeśli wygląd wymaga programów, Rexon je zainstaluje
   i poprosi o hasło.
4. Zmiana zdania – kliknij **↩️ Przywróć poprzedni stan**: wrócą dawny wygląd
   i ustawienia. Programy zainstalowane dla wyglądu zostaną, możesz je
   odinstalować samodzielnie.

![Okno „Zastosować „Jak w SteamOS”?” z listą zmian](../images/desktops-looks.png)

## Jeśli coś poszło nie tak

- **Po instalacji środowiska nie ma go na ekranie logowania.** Wyloguj się
  jeszcze raz. Jeśli Rexon napisał, że potrzebne jest ponowne uruchomienie,
  uruchom ponownie komputer. W Cinnamon, XFCE, MATE i LXQt sprawdź, którą
  sesję (X11 czy Wayland) wybierasz.
- **Środowisko uruchamia się bez panelu albo z błędami.** Zaloguj się do
  dowolnego innego środowiska albo zostań w tym i kliknij **🔧 Sprawdź moje
  środowisko**.
- **Motyw zepsuł panel.** Jeśli wcześniej kliknięto **🛟 Zapisz panel**,
  kliknij **↩️ Przywróć panel**.
- **Nie podoba się wygląd „jak w dystrybucji”.** Przycisk **↩️ Przywróć
  poprzedni** na jego kafelku.
- **Okno „Pakiet nie jest już aktualizowany”.** W systemie został pakiet,
  który usunięto z repozytoriów. Jeśli go nie używasz, Rexon może go
  odinstalować; w przeciwnym razie kliknij „Nie teraz”.
- **„Nie wykryto środowiska”.** Rexon nie rozpoznał środowiska, w którym
  pracujesz. Wybierz je z listy po lewej i kliknij **🔧 Sprawdź / napraw**
  na jego karcie.
- **Trzeba przywrócić poprzedni stan całego systemu.** Sam Rexon nie robi
  migawek systemu. Jeśli masz skonfigurowany snapper z snap-pac (tak bywa
  w CachyOS i innych dystrybucjach na Btrfs), migawka tworzy się
  automatycznie przed każdą instalacją i usunięciem pakietów i można do
  niej wrócić narzędziami snappera (np. przez Btrfs Assistant).
- **Po instalacji lub przełączeniu zepsuł się panel.** Przed instalacją
  i przełączeniem Rexon zapisuje panele wszystkich zainstalowanych
  środowisk; właściwy można przywrócić w **Ustawienia → 🛡️ Ochrona panelu**.
  Jeśli nowe środowisko przejęło domyślną przeglądarkę lub odtwarzacz,
  zajrzyj do **Ustawienia → 🔒 Ochrona domyślnych aplikacji**.

## Zobacz też

- [Wygląd](appearance.md) – motywy, ikony, kursory, czcionki, ekran logowania
- [Rozszerzenia](extensions.md) – pakiety `.rxn` i motywy Windows
- [Wallpaper Engine](wallpaper-engine.md) – tapety na żywo
- [Steam](steam.md) – film startowy i tła profilu
- [Ustawienia](settings.md) – kopie zapasowe i opcje Rexon
- [Spis treści przewodnika](../README.md)
