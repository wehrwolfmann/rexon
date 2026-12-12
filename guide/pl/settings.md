[English](../en/settings.md) | [Русский](../ru/settings.md) | [Deutsch](../de/settings.md) | [简体中文](../zh-CN/settings.md) | [Français](../fr/settings.md) | [Español](../es/settings.md) | [Українська](../uk/settings.md) | Polski | [Português (Brasil)](../pt-BR/settings.md)

# Ustawienia

Tutaj konfigurujesz sam Rexon (język, wygląd okna, ikona w zasobniku
systemowym) i kilka wspólnych rzeczy dla całego komputera: który menedżer
plików otwiera katalogi, które programy domyślnie otwierają pliki, tapeta
z obrazka lub wideo, dźwięki w tle i dźwięki zdarzeń. Sekcje idą z góry na
dół jedną wstęgą; część z nich pojawia się tylko tam, gdzie ma to sens (np.
ochrona panelu – tylko w środowiskach, których panel Rexon potrafi
zapisywać).

![Karta „Ustawienia”: język, skórka interfejsu, samouczek](../images/settings-top.png)

## Co jest na karcie

| Sekcja | Po co |
| --- | --- |
| 🌐 **Język** | Język okien, menu i komunikatów Rexon |
| 🎨 **Skórka interfejsu** | Kolory okna samego Rexon |
| **Samouczek przy pierwszym uruchomieniu** | Krótkie podpowiedzi nad oknem |
| 🔔 **Ikona w zasobniku systemowym** | Ikona przy zegarze i autostart |
| 📁 **Menedżer plików** | Który program otwiera katalogi |
| 🔧 **Szybkie przywracanie aplikacji** | Przywróć natywne programy bieżącego środowiska |
| 🧩 **Kompletność środowiska** | Sprawdź, czy wszystko, czego potrzebuje środowisko, jest zainstalowane |
| 🎬 **Tapeta (obraz / wideo / YouTube / web)** | Tapeta z pliku, wideo z YouTube lub Vimeo, strona internetowa |
| 📚 **Biblioteka tapet** | Pakiety tapet Rexon (.rxn) |
| 🪟 **Import motywów Windows** | Przenieś wygląd ze starego komputera z Windows |
| 🔒 **Ochrona domyślnych aplikacji** | Nie pozwól nowemu środowisku podmienić twoich programów |
| 🛡️ **Ochrona panelu** | Kopie paneli, apletów i skrótów klawiszowych dowolnego środowiska |
| 🪟 **Wygląd pulpitu** | Tylko przy zainstalowanym wyglądzie będącym forkiem Plasma (AeroShell itp.) |

Animacje, czcionki, przyciski paska tytułu okna, sygnalizacja uruchamiania
programów, ikony w programach, rozmycie tapety, dźwięki w tle i dźwięki
zdarzeń są na karcie „Wygląd”, tam, gdzie trzymają je Ustawienia systemowe
KDE.

Jeśli hasło zostało już wpisane, na górze karty widać pasek „🔓 Rexon może
zmieniać system do zamknięcia okna”. Przycisk **„Odbierz teraz”** cofa to
pozwolenie: następnym razem Rexon znowu zapyta o hasło.

## Jak zmienić język i skórkę

1. W sekcji **🌐 Język** wybierz język z listy. Pierwsza pozycja to „Jak
   w systemie”.
2. Język zmieni się po ponownym uruchomieniu Rexon: kliknij **„Uruchom
   ponownie Rexon”**.
3. W sekcji **🎨 Skórka interfejsu** wybierz wygląd okna: „Ciemna (Steam)” –
   domyślna, „Jasna”, „Ciemna (Material)”, „Synthwave / Neon Space Retro”
   albo „Systemowa (jak w systemie)”. Skórka zmienia się od razu.

Skórka to tylko kolory okna Rexon, a nie motyw całego środowiska. Motyw
środowiska zmienia się na karcie „Wygląd”.

## Samouczek przy pierwszym uruchomieniu

Przy pierwszym uruchomieniu Rexon pyta „Pokazać krótki samouczek?”.
Samouczek trwa około minuty i pokazuje, gdzie zmieniać motywy, tapety
i wygląd.

![Pytanie „Pokazać krótki samouczek?”](../images/settings-tour.png)

- Pole wyboru **„Pokazuj samouczek przy pierwszym uruchomieniu”** włącza
  i wyłącza to pytanie.
- Przycisk **„Uruchom samouczek ponownie”** uruchamia samouczek
  w dowolnej chwili.

## Ikona w zasobniku i autostart

![Ikona w zasobniku systemowym i menedżer plików](../images/settings-tray.png)

Rexon trzyma ikonę obok zegara: stamtąd dostępne są tapety, sekcje
i wyjście – bez otwierania okna. Dopóki ikona jest na miejscu, krzyżyk okna
chowa Rexon do zasobnika, a nie zamyka go.

- **„Uruchamiaj po zalogowaniu”** – Rexon uruchomi się w zasobniku po
  zalogowaniu, okno nie zostanie pokazane.
- **„Automatycznie pobieraj ikony i kursory do motywu”** – jeśli wybranemu
  motywowi brakuje ikon lub kursora, Rexon pobierze je do twojego katalogu
  domowego i zastosuje. Jeśli to wyłączysz, najpierw zapyta. O zestawy,
  które instaluje się tylko pakietami systemowymi, Rexon pyta zawsze.

Jeśli w sesji nie ma zasobnika, Rexon tak właśnie napisze: ikona nie
została dodana, a krzyżyk zamyka program jak zwykle.

## Menedżer plików

Wybierz, który program otwiera katalogi – i w Rexon, i w całym systemie.
**„Automatycznie (według środowiska)”** bierze natywny menedżer bieżącego
środowiska. Przy każdym widać, czy jest zainstalowany. Kliknij **„Zastosuj
ustawienia menedżera plików”**. Hyprland i inne menedżery okien nie mają
własnego menedżera plików – pasuje dowolny z listy.

## Jak przywrócić domyślne aplikacje

Po instalacji innego środowiska terminal, menedżer plików i edytor tekstu
mogą zostać zastąpione jego własnymi.

![Szybkie przywracanie aplikacji i kompletność środowiska](../images/settings-quick-restore.png)

**Szybko:** w sekcji **🔧 Szybkie przywracanie aplikacji** kliknij
**„Przywróć aplikacje …”** (jest tam nazwa twojego środowiska, np.
„Przywróć aplikacje MATE”).

**Twoje programy:** w sekcji **🔒 Ochrona domyślnych aplikacji**:

1. Włącz **„Włącz ochronę (zalecane)”**.
2. Zaznacz, co chronić: menedżer plików, przeglądarkę, pocztę, przeglądarkę
   obrazów, wideo, PDF, archiwa, muzykę, terminal. Obok widać, który
   program jest zapamiętany.
3. Kliknij **„📌 Zapamiętaj teraz”** – Rexon zapamięta twój obecny wybór.
4. Jeśli programy mimo to zostały podmienione, kliknij **„↩️ Przywróć
   poprzedni”**.

![Ochrona domyślnych aplikacji](../images/settings-protection.png)

## Kolory terminala po zmianie motywu

Niektóre terminale domyślnie biorą kolory tekstu i tła z motywu.
W nieudanym ciemnym motywie tekst może w nich stać się ciemnoszary na
czarnym. Dlatego po zmianie motywu GTK, motywu globalnego, schematu
kolorów, trybu jasnego/ciemnego, koloru akcentu albo wyglądu „Jak
w dystrybucji” Rexon sam daje takim terminalom własną czytelną parę
kolorów: jasny tekst na ciemnym tle dla ciemnego motywu, ciemny na jasnym –
dla jasnego.

- **Których terminali to dotyczy:** mate-terminal, gnome-terminal i Tilix
  (domyślnie biorą kolory motywu), a także xfce4-terminal i Terminator –
  jeśli mają włączone kolory z motywu. Konsole, Console, Ptyxis, kitty,
  Alacritty i inne terminale z własnymi schematami nie są ruszane.
- **Twoje kolory nie są ruszane.** Jeśli kolory w profilu wybrano ręcznie
  i są czytelne, Rexon je zostawi.
- **Jak wyłączyć:** w sekcji **🔒 Ochrona domyślnych aplikacji** odznacz
  **„Nie pozwalaj motywom psuć kolorów terminala (zalecane)”**. Domyślnie
  jest zaznaczone.
- **Jak przywrócić:** dawne kolory terminala Rexon zapamiętuje razem
  z motywem. Przycisk **„Przywróć stan sprzed „…””** na karcie „Wygląd”
  (albo **„↩️ Przywróć poprzedni stan”** przy wyglądzie „Jak w dystrybucji”)
  przywraca także je.

## Kopie panelu

Sekcja **🛡️ Ochrona panelu** zapisuje wygląd panelu, aplety i skróty
klawiszowe twojego środowiska i przywraca je, jeśli po instalacji innego
środowiska coś się zepsuło. Działa we wszystkich środowiskach Rexon: KDE
Plasma, GNOME, Cinnamon, MATE, XFCE, Budgie, Pantheon, LXQt, COSMIC,
Deepin, Wayfire, Hyprland, Sway, niri i river.

1. Kliknij **„📦 Zapisz kopię”**. Podpowiedź nad przyciskiem mówi, co
   dokładnie jest kopiowane w tym środowisku.
2. Kopie tego środowiska pojawią się na liście „Zapisane kopie”. Na każde
   środowisko przechowywanych jest do 10 kopii; pierwsza z nich –
   **„⭐ oryginalna, sprzed Rexon”** – nigdy nie jest usuwana.
3. Przed instalacją lub zmianą środowiska Rexon sam robi kopie paneli
   **wszystkich zainstalowanych środowisk** – najczęściej psuje się nie to
   środowisko, które jest instalowane, tylko sąsiednie.
4. Jeśli panel się zepsuł, kliknij **„Przywróć”** przy wybranej kopii
   i potwierdź. Kopie innych środowisk są niżej, w zwiniętym bloku
   **„Kopie innych środowisk”**: można je przywrócić także stąd –
   środowisko wczyta kopię przy następnym zalogowaniu do niego.

Co warto wiedzieć:

- GNOME, Budgie i Pantheon czytają część skrótów klawiszowych ze wspólnych
  ustawień. Jeśli przywrócisz skróty jednego z nich, zmienią się też
  w pozostałych – Rexon wymieni je w pytaniu przed przywróceniem.
- W KDE Plasma skróty wracają od razu. Jeśli któregoś skrótu nie dało się
  przekazać działającemu środowisku, Rexon powie, ile z nich zacznie
  działać po ponownym zalogowaniu. W river skróty zawsze działają dopiero
  po ponownym zalogowaniu.
- W Deepin przy przywracaniu skrótów usługi środowiska na sekundę
  uruchamiają się ponownie: motyw, pokaz slajdów tapet i zasilanie mogą
  mignąć. Rexon uprzedzi o tym zawczasu.
- Motywu, tapety, czcionek i kolorów ochrona panelu nie rusza: mają własne
  sekcje i własne „Przywróć poprzedni stan”.

## Tapety, dźwięki i inne

- **🎬 Tapeta** – **„🖼️ Obraz…”** i **„🎬 Wideo…”** ustawiają tapetę
  z pliku (obrazy JPG, PNG, WebP; wideo MP4, WebM, MKV i inne; Flash SWF).
  Niżej – link do YouTube lub Vimeo (**Jakość**, **Tryb**: „Strumieniowo”
  albo „Pobierz”) i tapety internetowe z linku lub z pliku HTML. YouTube
  wymaga programu yt-dlp: jeśli go nie ma, Rexon zaproponuje jego
  instalację. **„⏹️ Zatrzymaj tapetę na żywo”** usuwa tapetę na żywo.
- Tam też – dźwięk tapety: głośność, „Wyciszaj, gdy dźwięk gra inna
  aplikacja” i „Wstrzymuj tapetę, gdy zasłaniają ją okna”. Dźwięk zmienia
  się od razu, nie trzeba ponownie ustawiać tapety.

  ![Sekcja „Tapeta”](../images/settings-wallpaper.png)

- **🪟 Import motywów Windows** – **„📥 Wybierz plik motywu…”**: motywy
  (.themepack, .theme), style wizualne (.msstyles), ikony, kursory i tapety
  wideo DreamScene. Gotowy motyw pojawi się na karcie „Rozszerzenia”.
- **🧩 Kompletność środowiska** – **„Sprawdź i doinstaluj”** sprawdzi, czy
  wszystko, czego potrzebuje środowisko, jest zainstalowane (motywy,
  czcionki, dodatki), i zainstaluje brakujące. System zapyta o hasło.

## Jeśli coś poszło nie tak

- **Język się nie zmienił.** Kliknij **„Uruchom ponownie Rexon”** – język
  zmienia się dopiero po ponownym uruchomieniu.
- **Nie ma ikony przy zegarze.** W tej sesji nie ma zasobnika systemowego.
  Rexon działa jak zwykłe okno; „Uruchamiaj po zalogowaniu” i tak uruchomi
  go po zalogowaniu.
- **Nie udało się zmienić autostartu.** Szczegóły są w dzienniku Rexon.
- **Domyślne programy zmieniły się po instalacji środowiska.** Kliknij
  **„Przywróć aplikacje …”** albo **„↩️ Przywróć poprzedni stan”** w ochronie
  aplikacji.
- **„⚠️ Silnik tapet się nie wczytał – sekcja niedostępna”.** Sekcja tapet
  nie będzie działać, dopóki silnik tapet się nie uruchomi; otwórz kartę
  Wallpaper Engine i zobacz, co tam pisze.
- **Zniknęły animacje lub czcionki.** Są teraz na karcie „Wygląd” – na dole
  tej karty są linki prosto tam.
