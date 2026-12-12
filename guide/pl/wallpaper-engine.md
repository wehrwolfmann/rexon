[English](../en/wallpaper-engine.md) | [Русский](../ru/wallpaper-engine.md) | [Deutsch](../de/wallpaper-engine.md) | [简体中文](../zh-CN/wallpaper-engine.md) | [Français](../fr/wallpaper-engine.md) | [Español](../es/wallpaper-engine.md) | [Українська](../uk/wallpaper-engine.md) | Polski | [Português (Brasil)](../pt-BR/wallpaper-engine.md)

# Wallpaper Engine

Tutaj są tapety na żywo: sceny, wideo i tapety internetowe z Wallpaper
Engine, a także obrazy z darmowego katalogu Wallhaven. Tapetę można ustawić
na całym pulpicie albo na wybranym monitorze, zebrać tapety w listę
odtwarzania, która sama zmienia je co określony czas, i subskrybować nowe
tapety w Warsztacie Steam prosto z Rexon.

Kartę rysuje silnik tapet na żywo [waywallen](https://github.com/hypengw/waywallen):
jego okna są wbudowane w Rexon bez zmian, dlatego wygląd i podpisy różnią
się tu trochę od pozostałych kart. Rexon dodaje do niego własne podpowiedzi
i sam wyświetla tapety na twoim pulpicie.

> Aby korzystać z tapet z Warsztatu Steam, musisz mieć **kupiony
> Wallpaper Engine w Steam**: Warsztat udostępnia jego tapety tylko
> właścicielom. Bez zakupu działają wideo i obrazy z własnych katalogów oraz
> katalog Wallhaven.

![Karta Wallpaper Engine: po lewej panel sekcji, po prawej biblioteka tapet](../images/wallpaper-engine-library.png)

## Co jest na karcie

Po lewej – panel sekcji (przycisk „☰” na górze zwija go do ikon):

- **Tapety** – twoja biblioteka: wszystko, co jest na komputerze.
- **Odkrywaj** – katalogi w sieci: **Warsztat Steam** i **Wallhaven**.
- **Ekrany** – twoje ekrany i to, co jest na każdym z nich wyświetlane.
- **Stan** – czy silnik tapet działa i co teraz rysuje.
- Na dole: **Wtyczki**, **Ustawienia** (zachowanie samych tapet) i **O programie**.

Nad biblioteką – sortowanie (po nazwie, rozmiarze, dacie modyfikacji),
wyszukiwanie i przyciski po prawej: **Listy odtwarzania**, **Widok**
(rozmiar kart), **Filtry** (według typu, znaczników, kategorii wiekowej),
**Menedżer bibliotek** (które katalogi przeglądać) i **Odśwież**.

## W jakich środowiskach działa

Rexon sam wybiera, jak wyświetlić tapetę w twoim środowisku – niczego nie
trzeba konfigurować:

- **KDE Plasma** – tapety są wbudowywane w pulpit Plasma: ikony i kliknięcia
  na pulpicie działają jak zwykle.
- **Hyprland, Sway, niri, river, COSMIC, Wayfire** – tapety wyświetla sam
  silnik.
- **GNOME i Cinnamon w sesji Wayland** – tapety wyświetla rozszerzenie
  Rexon. Jeśli tapeta się nie pojawiła, włącz rozszerzenie, wyloguj się
  i zaloguj ponownie.
- **MATE, Xfce, Cinnamon, Budgie, LXQt, LXDE, Pantheon, Deepin i inne
  środowiska w sesji X11** – tapety wyświetla własny odtwarzacz Rexon.
  Część możliwości silnika może być tu niedostępna. Ikony na pulpicie
  w MATE pozostają nad tapetą na żywo, jeśli Caja obsługuje przezroczyste
  tło pulpitu – Rexon włącza je sam. Jeśli nie obsługuje, ikony są ukryte na
  czas działania tapety na żywo (karta powie o tym jednym wierszem) i wracają,
  gdy tapeta zostanie zatrzymana.

W kompozytorze Wayland, którego Rexon nie zna, tapet na żywo nie będzie.

Jeśli twoje środowisko samo rysuje tło (np. powłoki Noctalia lub
DankMaterialShell), na górze karty pojawi się pasek z wyjaśnieniem
i przyciskami **„Oddaj tapetę Rexon”** (wyłącza tło powłoki) i **„Zwróć
powłoce”** (włącza je z powrotem z poprzednim ustawieniem).

## Jak znaleźć i ustawić tapetę

1. Otwórz kartę **Wallpaper Engine** → sekcja **Tapety**.
2. Jeśli biblioteka jest pusta, kliknij **„Znajdź biblioteki
   automatycznie”**: Rexon znajdzie katalog Steam i już pobrane tapety
   Wallpaper Engine. Inny katalog można dodać przyciskiem **Menedżer
   bibliotek** → **„Dodaj bibliotekę”**.

   ![Pusta biblioteka z przyciskiem „Znajdź biblioteki automatycznie”](../images/wallpaper-engine-empty.png)

3. Kliknij kartę tapety. Po prawej otworzy się panel szczegółów: podgląd,
   opis, **Tryb wypełnienia** (przytnij, dopasuj, rozciągnij, wyśrodkuj),
   obrót, odbicie i **Właściwości**, które ustalił autor tapety (kolor,
   dźwięk, prędkość itp.).
4. Jeśli masz kilka monitorów, w panelu jest wiersz **„Zastosuj do”** –
   wybierz monitor albo **„Wszystkie”**.
5. Kliknij **„Zastosuj”**. Rexon sam wyświetli tapetę na pulpicie.

![Panel szczegółów tapety z przyciskiem „Zastosuj”](../images/wallpaper-engine-details.png)

Dopóki na pulpicie jeszcze nic nie jest wyświetlane, sekcja **Ekrany** może
być pusta i mówić „Tapety Wallpaper Engine nie są jeszcze wyświetlane na
pulpicie…”. To normalne: po pierwszym „Zastosuj” ekrany się pojawią.

## Ekrany

W sekcji **Ekrany** widać każdy ekran i tapetę na nim. Można tu:

- zmienić nazwę monitora (**„Edytuj ekran”**) i wybrać dla niego tryb
  wypełnienia;
- wstrzymać tapetę na jednym monitorze (**„Wstrzymaj ekran”**);
- połączyć kilka monitorów w **płótno** (**„Utwórz płótno”**), aby jedna
  tapeta rozciągnęła się na wszystkie ekrany naraz.

![Sekcja „Ekrany” przed pierwszym zastosowaniem tapety](../images/wallpaper-engine-displays.png)

## Listy odtwarzania: tapety zmieniają się same

1. W sekcji **Tapety** zaznacz kilka kart: kliknij prawym przyciskiem myszy
   (albo z wciśniętym Ctrl, albo długim naciśnięciem).
2. Na dole pojawi się panel – kliknij **„Nowa lista odtwarzania”**, wpisz
   nazwę i **„Utwórz”**. Istniejącą listę można uzupełnić przyciskiem
   **„Dodaj do listy odtwarzania”**.

   ![Zaznaczone dwie karty, na dole panel z „Nowa lista odtwarzania”](../images/wallpaper-engine-select.png)

3. Otwórz spis przyciskiem **Listy odtwarzania** (po prawej nad biblioteką).
   Każda lista ma przyciski: **„Odtwórz listę”**, **„Edytuj listę”**,
   **„Zmień tapetę”** i **„Usuń listę”**. Nad spisem można wybrać, na
   których monitorach odtwarzać (**„Wszystkie”** obejmuje też monitory
   podłączone później).

   ![Spis list odtwarzania](../images/wallpaper-engine-playlists.png)

4. W **„Edytuj listę”** wybierz **Tryb** – **Po kolei**, **Przetasuj** albo
   **Losowo** – i **Interwał zmiany** (godziny, minuty, sekundy). Zapisz
   znaczkiem na górze.

![Edycja listy odtwarzania: tryb i interwał zmiany](../images/wallpaper-engine-playlist-edit.png)

## Warsztat Steam: subskrypcja nowych tapet

Potrzebny jest kupiony Wallpaper Engine w Steam i uruchomiony klient Steam.

1. Otwórz sekcję **Odkrywaj** i na pierwszej liście wybierz **Warsztat
   Steam**.
2. Kliknij **„Zaloguj się do Steam”** i zeskanuj kod QR aplikacją mobilną
   Steam. Rexon nie widzi hasła do Steam i o nie nie pyta.

   ![Odkrywaj → Warsztat Steam przed zalogowaniem](../images/wallpaper-engine-discover.png)

3. Po zalogowaniu pojawi się katalog. Sortowanie – „Popularne (dziś)”,
   „Popularne (tydzień)” i tak dalej, „Ostatnio dodane”, „Najwyżej
   oceniane”; jest wyszukiwanie i **Filtry**. Pozycja **„Moje
   subskrypcje”** pokazuje to, co już subskrybujesz.
4. Otwórz tapetę i kliknij **„Subskrybuj”**. Pliki pobiera sam klient
   Steam – nie zamykaj go, a tapety pojawią się w sekcji **Tapety**
   automatycznie.
5. Subskrypcję można anulować tam samo (**„Anuluj subskrypcję”**) albo
   w panelu szczegółów tapety w bibliotece.

Tapety z oznaczeniem 18+ są ukryte, dopóki sam nie włączysz tego filtra
(Rexon zapyta jeszcze raz).

**Wallhaven** to drugie źródło w **Odkrywaj**: darmowe obrazy, logowanie nie
jest potrzebne. Obraz, który ci się spodoba, możesz pobrać przyciskiem
**„Pobierz”**.

## Ustawienia tapet

Przycisk **Ustawienia** na dole panelu sekcji otwiera ustawienia samego
silnika:

- **Automatyczna pauza** – co robić z tapetą, gdy otwarte jest dowolne,
  aktywne, zmaksymalizowane lub pełnoekranowe okno, sesja jest zablokowana
  albo komputer działa na baterii: nic, wycisz dźwięk, wstrzymaj albo
  zatrzymaj. Dzięki temu gry i filmy nie dzielą karty graficznej z tapetą.
- **Dźwięk** – głośność i „Wyciszaj, gdy dźwięk odtwarzają inne
  aplikacje”.
- **Efekt zmiany tapety** i jego czas trwania, **Wykluczone okna**, pamięć
  podręczna obrazów z sieci.

![Ustawienia silnika tapet](../images/wallpaper-engine-settings.png)

## Jeśli coś poszło nie tak

- **„Uruchamianie silnika tapet waywallen…” trwa długo.** Pierwsze
  uruchomienie po instalacji może zająć minutę lub dwie: silnik sam się
  rozpakowuje. Poczekaj.
- **„Silnik tapet waywallen nie uruchomił się”.** Kliknij **„Ponów
  uruchomienie”**. Jeśli to nie pomoże, zajrzyj do sekcji **Stan** →
  **Dzienniki**.
- **Biblioteka jest pusta, choć tapety są kupione.** Sprawdź, czy Steam już
  je pobrał (są w `steamapps/workshop/content/431960`), i kliknij
  **„Znajdź biblioteki automatycznie”** albo **Odśwież**. Jeśli Steam jest
  zainstalowany w niestandardowym miejscu, dodaj jego katalog w **Menedżerze
  bibliotek** – potrzebny jest katalog, w którym leży `steamapps`.
- **Subskrypcja jest, ale tapeta się nie pojawiła.** Klient Steam musi być
  uruchomiony – to on pobiera tapety, a nie Rexon.
- **W KDE Plasma na górze jest ostrzeżenie o module tapet Plasma.** Kliknij
  **„Zainstaluj wersję Rexon”** – Rexon zainstaluje odpowiedni moduł.
- **W GNOME lub Cinnamon tapety nie widać.** Włącz rozszerzenie Rexon,
  wyloguj się i zaloguj ponownie.
- **Tapetę rysuje powłoka, a nie Rexon.** Kliknij **„Oddaj tapetę Rexon”**
  na pasku u góry karty.
