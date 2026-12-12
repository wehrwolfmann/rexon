[English](../en/appearance.md) | [Русский](../ru/appearance.md) | [Deutsch](../de/appearance.md) | [简体中文](../zh-CN/appearance.md) | [Français](../fr/appearance.md) | [Español](../es/appearance.md) | [Українська](../uk/appearance.md) | Polski | [Português (Brasil)](../pt-BR/appearance.md)

# Wygląd

Tutaj zmienia się wygląd komputera: motywy, kolory, ikony, kursory, czcionki,
dekoracje okien, animacje, ekran logowania i ekran rozruchu. Rexon pokazuje
tylko to, co naprawdę działa w twoim środowisku graficznym, i wprost mówi, na
co wpłynie każda sekcja – na samo środowisko, na wszystkie aplikacje czy tylko
na niektóre. Nowe motywy można pobrać ze sklepu KDE Store, z AUR, z Cinnamon
Spices albo zainstalować z pliku, który już jest na komputerze.

![Karta „Wygląd”: pasek boczny z grupami sekcji po lewej, kafelki aktywnych motywów po prawej](../images/appearance-overview.png)

## Jak zbudowana jest karta

Po lewej – pasek boczny z sekcjami, po prawej – zawartość wybranej sekcji.
Nad zawartością:

- **Szukaj** – szuka po nazwie, autorze i znacznikach.
- **Sklep:** – skąd brać nowe motywy: **KDE Store**, **AUR** albo
  **Wszystkie** (oba w jednej liście). Sekcje Cinnamon mają zamiast tego
  katalog Cinnamon Spices – ten sam, co w ustawieniach samego Cinnamon.
- **Bieżące środowisko:** – dla którego środowiska pokazywać wygląd. Zwykle
  wykrywa się ono samo na podstawie bieżącej sesji. Można wybrać inne
  środowisko, na przykład żeby zawczasu dobrać motywy dla środowiska, na które
  zamierzasz się przesiąść. Kafelkowe menedżery okien (Hyprland, Sway, niri)
  są zebrane w jednej pozycji: zestaw motywów mają taki sam.
- **Sortowanie** – „🆕 Najnowsze”, „⬇️ Najczęściej pobierane”, „⭐ Najwyżej
  oceniane”, „🔤 Alfabetycznie”.
- **Zainstaluj z pliku…** – zainstaluj motyw, który już jest na komputerze.
- **🔄 Odśwież katalog** – wczytaj listę od nowa.

W sekcji najpierw są już zainstalowane motywy, niżej – pozycje ze sklepu.
Na dole – przyciski „← Wstecz” i „Dalej →” do przewijania stron.

### Przegląd

Pierwsza grupa paska bocznego to „Przegląd”. Te sekcje nie są związane z
jednym rodzajem wyglądu:

- **Aktywne** – wszystko, co jest włączone w tej chwili: motyw, ikony, kursor,
  ekran rozruchu, efekty okien i tak dalej.
- **Pobrane** – to, co zainstalowano samodzielnie.
- **Systemowe** – to, co przyszło razem z systemem i pakietami.
- **Ulubione** – motywy oznaczone przyciskiem „☆ Ulubione”.
- **Popularne** i **Nowe** – witryna sklepu z tym, co najchętniej wybierane
  dla twojego środowiska: ikonami, kursorami, motywami GTK, tapetami i resztą.

### Grupy sekcji

Pozostałe sekcje są rozłożone w grupy. Nagłówek grupy odpowiada na pytanie
„na co to wpłynie”:

- **Środowisko „…”** – natywny wygląd środowiska wybranego w polu
  „Bieżące środowisko”.
- **Dla wszystkich aplikacji** – to, co przejmują wszystkie aplikacje: ikony,
  kursory, motywy GTK, czcionki, dźwięki, tapety.
- **Aplikacje Qt i KDE** – pojawia się poza KDE i LXQt. Tu są kolory i styl
  aplikacji takich jak VLC, qBittorrent, Krita, Dolphin. Samo środowisko się
  przy tym nie zmienia.
- **Widżety pulpitu** – widżety Plasma, desklety Cinnamon i widżety Conky
  (zegar, pogoda, czujniki systemu; Conky działa w każdym środowisku).
- **System: rozruch i logowanie** – ekran logowania i ekran rozruchu przy
  włączaniu komputera. Są wspólne dla wszystkich środowisk na tym komputerze.

Jeśli sekcji dla twojego środowiska nie ma, Rexon jej nie pokazuje. A jeśli
otworzysz sekcję, która w wybranym środowisku nie działa, zamiast pustej półki
pojawi się wyjaśnienie dlaczego i rada, żeby wybrać inną sekcję po lewej.

### Kafelek motywu

Każdy motyw ma kafelek z obrazkiem, nazwą i przyciskami:

- **Zainstaluj** – pobierz i zainstaluj motyw ze sklepu;
- **🎨 Zastosuj** – włącz już pobrany motyw;
- **✅ Zastosowano** – motyw jest teraz włączony (kliknięcie zastosuje go
  ponownie);
- **▶️ Włącz** / **⏸️ Wyłącz** – przy dodatkach: efektach i skryptach KWin,
  rozszerzeniach i apletach;
- **▶️ Uruchom** / **⏹️ Zatrzymaj** – przy widżetach Conky;
- **☆ Ulubione** – oznacz motyw;
- **🗑️** – usuń.

Kliknięcie obrazka otwiera stronę motywu: zrzuty ekranu (strzałki ◀️ ▶️
przewijają, kliknięcie otwiera obrazek na cały ekran), opis, ocenę, liczbę
pobrań, komentarze i przyciski **🌐 Otwórz na stronie** i
**🔗 Kopiuj odnośnik**. Z powrotem – **← Powrót do katalogu**.

![Strona motywu ze sklepu: zrzuty ekranu, opis i przycisk „Zainstaluj”](../images/appearance-detail.png)

## Sekcje

### Motywy globalne

Motyw globalny to gotowy zestaw wszystkiego naraz: kolory, styl aplikacji,
dekoracje okien, ikony, kursory, ekran powitalny, a czasem układ paneli. Nad
kafelkami jest przycisk **Zapisz bieżący wygląd…** i blok **Jasny i ciemny**
(o nim niżej).

Kliknij „🎨 Zastosuj” przy motywie – otworzy się okno „Zastosować „…”?”.
Widać w nim, co dokładnie zainstaluje motyw. Przycisk **Wybierz, co
zastosować…** rozwija szczegółową listę: można odznaczyć to, czego nie trzeba
zmieniać.

![Okno stosowania motywu globalnego ze szczegółową listą części](../images/appearance-global-apply.png)

Pozycja **Układ pulpitu i widżetów** jest domyślnie wyłączona. Jeśli ją
włączyć, Rexon ostrzeże: układ usunie obecne pulpity, panele, doki i widżety
i zastąpi je tymi, które są zdefiniowane w motywie.

Motywy globalne są zrobione dla KDE Plasma, ale Rexon potrafi stosować je
także w innych środowiskach – częściami, tylko to, co w danym środowisku
istnieje: kolory (dla aplikacji Qt), styl aplikacji, ikony, kursory, czcionki
i przyciski paska tytułu. To, co istnieje tylko w Plasma (panele, styl Plasma,
ekran powitalny Plasma), jest na liście wyłączone, a obok napisano dlaczego.

### Kolory: schematy kolorów, kolor akcentu, jasny i ciemny

W KDE sekcja nazywa się **Schematy kolorów**, w innych środowiskach –
**Kolory aplikacji Qt** (tam schemat koloruje tylko aplikacje Qt i KDE). Nad
kafelkami jest przełącznik **Widok:** – „Wszystkie”, „Jasne”, „Ciemne”.

![Sekcja „Schematy kolorów”: bloki „Kolor akcentu” i „Jasny i ciemny” nad kafelkami schematów](../images/appearance-colors.png)

**Kolor akcentu** – kolor zaznaczenia, pól wyboru i aktywnych przycisków.
Warianty:

- **Ze schematu kolorów** (albo **Jak w motywie** w innych środowiskach) –
  taki, jaki jest ustawiony w schemacie;
- **Z tapety** – kolor jest brany z obrazka na pulpicie. Rexon aktualizuje
  go, kiedy sam zmienia tapetę; jeśli tapetę zmieniono nie przez Rexon,
  kliknij ponownie „Z tapety”;
- **Własny kolor** – jedno z gotowych kółek albo dowolny przez
  **Wybierz kolor…**.

Pod przyciskami napisano, kto dostanie kolor w twoim środowisku. Na przykład
w GNOME jest tylko dziewięć kolorów akcentu i aplikacje GTK 4 dostaną
najbliższy. Przycisk **Przywróć poprzedni stan** przywraca kolor, który był
ustawiony przed Rexon.

**Jasny i ciemny** – pary motywów na dzień i na noc. Blok jest w sekcjach
„Motywy globalne” i „Schematy kolorów” w KDE oraz „Schematy kolorów” i
„Motywy GTK” w innych środowiskach.

1. Zaznacz części, które mają się zmieniać: motyw globalny (tylko KDE),
   schemat kolorów, motyw GTK, ikony, tapeta.
2. Dla każdej wybierz wariant jasny i ciemny.
3. Kliknij **Jasny**, **Ciemny** albo **Automatycznie**. W trybie
   „Automatycznie” wybierz **Od zachodu do wschodu słońca** (miejsce jest
   ustalane na podstawie strefy czasowej albo wpisywane jako szerokość i
   długość geograficzna) albo **O ustalonych godzinach** – „Jasny od” i
   „Ciemny od”.
4. Kliknij **Zapisz**.

Pole wyboru **Jasny lub ciemny tryb aplikacji** przełącza przy okazji tryb
aplikacji, które potrafią podążać za systemem. W nagłówku zwiniętego bloku
widać, co jest teraz włączone, na przykład „Jasny i ciemny: według
harmonogramu 07:00–19:00”.

Zainstalowany schemat kolorów ma na swojej stronie przyciski **Edytuj…**
(główne kolory schematu; jeśli jest zainstalowany edytor KDE – otwiera się on)
i **Utwórz na jego podstawie…** (nowy schemat z tego, oryginał zostaje bez
zmian).

### Dekoracje okien i przyciski paska tytułu

Dekoracje okien w każdym środowisku są inne: w KDE – **Dekoracje okien
(Aurorae)**, w XFCE, MATE i LXQt (Openbox, labwc) – **Obramowania okien**.
W Cinnamon dekoracje rysuje motyw GTK.

Przyciski paska tytułu okna ustawia się tam samo, w sekcji dekoracji: przycisk
**⚙️ Ustawienia** w jej nagłówku (jak karta „Przyciski paska tytułu” modułu
„Dekoracje okien” KDE), z powrotem – **←  Powrót do katalogu**. W Cinnamon to
sekcja **Motyw Cinnamon**; w środowiskach bez własnej sekcji dekoracji (GNOME,
Budgie, Pantheon, COSMIC, Deepin, kafelkowe) – sekcja **Motywy GTK**: tam
paski tytułu rysuje motyw GTK albo same aplikacje GTK. W ustawieniach:

- **Położenie przycisków:** – „Po prawej (jak w Windows)” albo „Po lewej (jak
  w macOS)”;
- przyciski można przeciągać między półką a paskiem „Pasek tytułu okna”; bez
  myszy – wybierz przycisk i klikaj „W lewo”, „W prawo”, „Usuń z paska
  tytułu”, „Dodaj po lewej”, „Dodaj po prawej”;
- **Rozmiar obramowania okna:** – od „Bez obramowania” do „Ogromne”;
- w KDE jeszcze trzy pola wyboru: zamykanie okien podwójnym kliknięciem
  przycisku menu, pokazywanie podpowiedzi przycisków i zawsze widoczny przycisk
  „Ukryj przed zrzutami i nagrywaniem ekranu”;
- **Domyślne** – przywróć pierwotny układ.

Jeśli jakiegoś przycisku menedżer okien twojego środowiska nie ma, Rexon o tym
powie.

![Przyciski paska tytułu okna w ustawieniach sekcji dekoracji](../images/appearance-windowbuttons.png)

### Styl aplikacji

**Styl aplikacji** (poza KDE i LXQt – **Styl aplikacji Qt (Kvantum)**)
pokazuje w jednej siatce style Qt i motywy Kvantum. Przełącznik nad siatką:
„Wszystkie”, „Style Qt”, „Kvantum”. Nowe motywy Kvantum pochodzą z KDE Store,
gotowe style Qt (Darkly, Lightly, Klassy) – z AUR.

### Ikony, kursory, informacja o uruchamianiu

- **Ikony** i **Kursory** – motywy ikon i wskaźnika. Przycisk
  **⚙️ Ustawienia** w nagłówku sekcji „Ikony” otwiera w tym samym miejscu ikony
  w menu i na przyciskach oraz podpisy na paskach narzędzi w aplikacjach
  („Tylko ikony”, „Tylko tekst”, „Tekst obok ikon”, „Tekst pod ikonami”);
  **←  Powrót do katalogu** wraca do motywów. W sekcji kursorów
  jest pole **Rozmiar:** – rozmiar wskaźnika w pikselach. Rexon stosuje go w
  ustawieniach środowiska, w aplikacjach GTK i Qt oraz w konfiguracji sway,
  niri lub Hyprland.
- **Informacja o uruchamianiu** (tylko KDE) – przycisk **⚙️ Ustawienia** w
  nagłówku sekcji „Kursory”: jak wskaźnik i pasek zadań pokazują, że
  aplikacja się uruchamia: wskaźnik „Brak”, „Statyczny”, „Migający” albo
  „Podskakujący”, animacja przycisku na pasku zadań i po jakim czasie ją
  zatrzymać. Gdzie środowisko nie ma takiego ustawienia, nie ma też przycisku.

### Motywy GTK

Motywy aplikacji GTK (Firefox, GIMP, większość aplikacji GNOME, XFCE, MATE,
Cinnamon). W środowiskach GNOME, Cinnamon, MATE i XFCE obok są też własne
sekcje: **Motyw powłoki GNOME**, **Motyw Cinnamon**, **Motyw LXQt** i inne.
W środowiskach bez animacji okien przycisk **⚙️ Ustawienia** w nagłówku
sekcji otwiera pole wyboru **Bez animacji** – animacje wewnątrz aplikacji.

### Czcionki i zarządzanie czcionkami

Sekcja **Czcionki** (z ikoną 🔤 w grupie „Dla wszystkich aplikacji”) –
czcionki ze sklepu KDE Store. Przycisk **⚙️ Ustawienia** w jej nagłówku
otwiera w tym samym miejscu czcionki systemowe: czcionki interfejsu,
terminala, małych podpisów, pasków narzędzi, menu i pasków tytułu okien;
**←  Powrót do katalogu** wraca do sklepu. Kliknij przycisk danej czcionki,
żeby wybrać rodzinę i rozmiar, albo **🔤 Zmień wszystkie czcionki…**, żeby
ustawić jedną czcionkę wszystkim naraz. Niżej – **Wygładzanie tekstu**
(wygładzanie, renderowanie subpikselowe, hinting) i **Wymuś DPI czcionek**.

![Ustawienia sekcji „Czcionki”](../images/appearance-fonts.png)

Przycisk **🗂️ Zarządzanie czcionkami…** otwiera listę wszystkich czcionek na
komputerze:

- próbka każdej czcionki i tablica jej znaków;
- **➕ Zainstaluj z pliku…** – dla siebie albo dla wszystkich użytkowników (w
  drugim przypadku Rexon zapyta o hasło administratora);
- **Usuń** – tylko czcionki zainstalowane samodzielnie. Czcionki systemowe
  można tylko obejrzeć;
- **Wyłącz** / **Włącz** – ukryj czcionkę przed wszystkimi aplikacjami bez
  usuwania pliku;
- **🔍 Znajdź duplikaty** – kroje, które są w kilku plikach;
- własne grupy czcionek (**➕ Nowa grupa…**), włączanie i wyłączanie całej
  grupy, eksport grupy do archiwum ZIP.

### Tapety i dźwięki

- **Tapety HD** – obrazki na pulpit ze sklepu. Przycisk
  **⚙️ Ustawienia** w nagłówku sekcji – **🌫️ Rozmycie tapety**: rozmywa
  tapetę-obrazek, żeby ikony i okna na niej były czytelniejsze (suwak
  **Siła**, **Rozmyj tapetę**, **Usuń rozmycie**); oryginał zostaje zachowany.
  Jeśli na komputerze jest Razer Axon (pod Wine), w polu **Sklep:** jest też
  **Razer Axon** – pobrane w nim tapety: wyszukiwanie po nazwach lub tagach,
  sortowanie i filtry jak w samym Axon; kliknięcie prawym przyciskiem na
  kafelku – **Zastosuj** (na wszystkich ekranach), **Przejdź do położenia
  pliku** i **Szczegóły**. W **⚙️ Ustawieniach** sekcji jest wtedy blok
  **Razer Axon**: **Przygotowuj tapety zawczasu** i **Przywróć oryginalne
  opisy**.
- **Tapety-wtyczki** (tylko KDE) – tapety na żywo Plasma.
- **Dźwięki** – motywy dźwiękowe. Dźwięków motywu można posłuchać przed
  instalacją (**🔊 Odsłuchaj przed instalacją**): motyw jest pobierany do
  katalogu tymczasowego i nic się nie instaluje. Jeśli dźwięki systemowe są
  wyłączone, Rexon zaproponuje przycisk **Włącz**. Przycisk **⚙️ Ustawienia** w
  nagłówku sekcji – **🔔 Dźwięki zdarzeń** (motyw dźwiękowy środowiska,
  włączanie dźwięków zdarzeń, test dźwięku) i **🔊 Dźwięki w tle**
  (**➕ Dodaj plik…** odtwarza dźwięk w pętli, głośność, **⏹️ Zatrzymaj
  wszystkie**, lista odtwarzanych). Dźwięki w tle grają także po wyjściu z
  sekcji.

Ruchome tapety – na karcie Wallpaper Engine.

### Animacje i efekty ekranu

Te sekcje są ostatnie w grupie środowiska.

- **Animacje** – **Bez animacji** albo **Szybkość animacji:** od „Wolno” do
  „Szybko”, do tego wybór efektów: otwieranie i zamykanie okien, minimalizacja,
  przełączanie pulpitów, okna wyskakujące i tak dalej. Gdzie menedżer okien
  nie ma animacji okien (MATE, Xfce, LXQt, Deepin, sway i inne kafelkowe
  oprócz Hyprland i niri), sekcji nie ma: pole wyboru **Bez animacji** dla
  aplikacji jest pod przyciskiem **⚙️ Ustawienia** w sekcji „Motywy GTK”.
- **Efekty ekranu** – ekran jak stary monitor kineskopowy, zdarta kaseta
  wideo albo taśma filmowa: „Linie skanowania”, „Kineskop”, „Zielony monitor”,
  „Bursztynowy monitor”, „Kaseta VHS”, „Telewizja analogowa”, „Taśma
  filmowa”, „Czarno-biały”. Suwaki **Siła:** i **Szybkość ruchu:**. Jak
  sekcja działa w twoim środowisku i czego do tego potrzeba, napisano u góry
  (wiersz „Wymaga: …”). Tam, gdzie efektów nie da się włączyć w żaden sposób
  (sway, river, labwc, niri, Budgie, Deepin), sekcji nie ma; w MATE, Xfce i
  LXQt nie ma jej w sesji Wayland – tam efekty działają tylko na X11.

![Sekcja „Efekty ekranu” w MATE](../images/appearance-screeneffects.png)

### Widżety

- **Widżety** (KDE) – widżety Plasma ze sklepu.
- **Desklety Cinnamon**, **Aplety Cinnamon**, **Rozszerzenia Cinnamon**,
  **Akcje Nemo** – z Cinnamon Spices.
- **Widżety Conky** – zegar, pogoda, czujniki systemu. Ich przycisk to
  **▶️ Uruchom** / **⏹️ Zatrzymaj**, a na stronie widżetu jest pole wyboru
  **Uruchamiaj po zalogowaniu**.

### Ekran logowania, ekran blokady, ekrany startowe

- **Ekran logowania** – motywy SDDM. Nad nimi jest blok **Menedżer
  logowania**: który program pokazuje ekran logowania i który będzie główny
  (nowy główny pojawi się po ponownym uruchomieniu komputera, bieżąca sesja
  nie jest przerywana). Jeśli ekran logowania rysuje Plasma Login Manager, nie
  ma on motywów zewnętrznych – Rexon zaproponuje **Otwórz ustawienia ekranu
  logowania**.
- **Ekran rozruchu (Plymouth)** – to, co widać przy włączaniu komputera,
  przed zalogowaniem.
- **Ekran blokady** (KDE i Deepin) – dwa tryby: **🔒 Pełne motywy**
  (stosowana jest tylko część motywu odpowiedzialna za blokadę) i
  **🖼️ Tapeta ekranu blokady** (obrazek w tle, wygląd ekranu się nie zmienia).
- **Ekran powitalny KDE** – ekran pokazywany przy logowaniu do Plasma.

Ekran logowania i ekran rozruchu są systemowe: przy instalacji Rexon zapyta o
hasło administratora. W SteamOS (Steam Deck, Steam Machine) te sekcje są
zablokowane, a Rexon od razu wyjaśnia dlaczego.

### Sekcje poszczególnych środowisk

- KDE: **Style Plasma**, **Przełącznik okien (Alt+Tab)**, **Skrypty
  KWin**, **Efekty KWin** – nowe efekty z KDE Store; przycisk
  **⚙️ Ustawienia** u góry sekcji włącza i konfiguruje efekty, które już są w
  KWin („Magiczna lampa”, przezroczystość, rozmycie i inne) – z wyszukiwaniem
  i przyciskiem „Konfiguruj…” przy każdym.
- GNOME: **Motyw powłoki GNOME**, **Rozszerzenia GNOME**.
- MATE: **Układ panelu** – gotowe układy panelu jednym kliknięciem.

## Jak to zrobić

### Zastosować motyw globalny częściami

1. Otwórz **Motywy globalne**.
2. Kliknij **🎨 Zastosuj** przy wybranym motywie (albo **Zainstaluj**, jeśli
   go jeszcze nie ma, a potem „Zastosuj”).
3. W oknie kliknij **Wybierz, co zastosować…**.
4. Odznacz to, czego nie trzeba zmieniać, na przykład „Ikony” albo
   „Kursory”.
5. Kliknij **Zastosuj**.

W innych środowiskach okno od razu otwiera się w wersji szczegółowej, a
wyłączone pozycje wyjaśniają, dlaczego nie da się ich tu przenieść.

### Zapisać bieżący wygląd

1. Otwórz **Motywy globalne**.
2. Kliknij **Zapisz bieżący wygląd…**.
3. Wpisz **Nazwa:** (i w razie potrzeby **Autor:**).
4. Na liście **Co zapisać:** zostaw zaznaczone to, co potrzebne.
5. Wybierz obrazek dla kafelka: **Zrób zrzut ekranu…**, **Wybierz
   obrazek…** albo **Kafelek w kolorach motywu**.
6. Kliknij **Zapisz**.

Nowy motyw od razu pojawi się wśród kafelków. Można go zastosować tutaj albo
w dowolnym innym środowisku – w całości lub częściami – także w Plasma.

![Okno „Zapisz bieżący wygląd”](../images/appearance-save.png)

### Zmienić kolory, akcent, jasny i ciemny

1. Otwórz **Schematy kolorów** (albo **Kolory aplikacji Qt**).
2. Kliknij **🎨 Zastosuj** przy wybranym schemacie.
3. W bloku **Kolor akcentu** wybierz **Ze schematu kolorów**, **Z tapety**
   albo **Własny kolor**.
4. Żeby wygląd sam zmieniał się w dzień i w nocy, rozwiń **Jasny i
   ciemny**, wybierz pary motywów, kliknij **Automatycznie** i **Zapisz**.

### Zainstalować motyw ze sklepu, z AUR albo z pliku

**Ze sklepu:**

1. Otwórz wybraną sekcję, na przykład **Ikony**.
2. W polu **Sklep:** zostaw **KDE Store**.
3. Znajdź motyw wyszukiwaniem albo na liście i kliknij **Zainstaluj**.
4. Gdy instalacja się zakończy, kliknij **🎨 Zastosuj**.

![Witryna „Popularne” z przyciskami „Zainstaluj”](../images/appearance-popular.png)

**Z AUR** (dystrybucje oparte na Arch):

1. W polu **Sklep:** wybierz **AUR** (albo **Wszystkie**).
2. Wpisz w wyszukiwarkę przynajmniej kilka liter.
3. Otwórz stronę pakietu. Rexon pokazuje, czy wszystko jest z nim w
   porządku: czy pakiet jest porzucony, czy oznaczono go jako nieaktualny, czy
   zmienił się opiekun, czy nie ma za mało głosów. Przycisk
   **📄 Pokaż PKGBUILD** pokazuje przepis budowania.
4. Kliknij **Zainstaluj**. Pakiet jest budowany ze źródeł – to może
   potrwać. Do budowania potrzebny jest paru albo yay.

**Z pliku:**

1. Kliknij **Zainstaluj z pliku…**.
2. Kliknij **Wybierz pliki…** albo **Wybierz katalog…**.
3. Wskaż archiwum, katalog albo pojedyncze pliki – czcionki, kursory i ikony z
   Windows, schematy kolorów, tapety.

Rexon sam rozpozna, co to jest, i zainstaluje w odpowiedniej sekcji. Jeśli
motyw zmienia ekran systemowy (logowanie, rozruch), Rexon poprosi o
zainstalowanie go z tamtej sekcji – tam zostaniesz zapytany o hasło
administratora.

### Przywrócić poprzedni stan

- Po zastosowaniu motywu nad kafelkami pojawia się wiersz
  **„Przywróć stan sprzed „…””**: przed zastosowaniem Rexon zapisał to, co
  było. Już otwarte aplikacje mogą pokazać przywrócenie dopiero po ponownym
  uruchomieniu albo ponownym zalogowaniu.
- Poza Plasma schematy kolorów mają **Przywróć poprzednie kolory**.
- Kolor akcentu i efekty ekranu mają **Przywróć poprzedni stan**.
- W sekcjach z przyciskiem **Domyślne** („Przyciski paska tytułu okna”,
  „Informacja o uruchamianiu”, „Animacje” i in.) przywraca on pierwotne
  ustawienia.
- Motyw usunięty przyciskiem 🗑️ jest najpierw tylko oznaczany: na dole przez
  kilka sekund widać wiersz z przyciskiem **Cofnij**.

### Włączyć efekt ekranu

1. Otwórz **Efekty ekranu**.
2. Wybierz efekt, na przykład **Kineskop**.
3. Ustaw **Siła:** i **Szybkość ruchu:**. Efekty ruchome cały czas obciążają
   kartę graficzną; przy ustawieniu **Bez ruchu** obraz się nie zmienia i
   prawie nic nie kosztuje.
4. Kliknij **Zastosuj**.
5. Pojawi się pytanie „Zachować ten efekt? W przeciwnym razie za 15 s ekran
   wróci do poprzedniego stanu”. Kliknij **Zachowaj**. Jeśli ekran zrobił się
   ciemny albo nieczytelny, nic nie klikaj: po 15 sekundach wszystko wróci
   samo. Przycisk **Cofnij** przywraca od razu.

Żeby wyłączyć efekt, wybierz **Wyłączone** i kliknij „Zastosuj” albo kliknij
**Przywróć poprzedni stan**.

## Jeśli coś poszło nie tak

- **Sekcji nie ma na pasku bocznym.** To znaczy, że w wybranym środowisku nie
  działa. Sprawdź pole **Bieżące środowisko:** – może wybrano nie to
  środowisko.
- **Motyw się zastosował, ale aplikacja wygląda po staremu.** Już otwarte
  aplikacje często przejmują nowy wygląd dopiero po ponownym uruchomieniu albo
  ponownym zalogowaniu.
- **Schemat kolorów nie dotarł do aplikacji Qt poza KDE.** Rexon powie, jeśli
  nie jest zainstalowany qt6ct: bez niego kolory dostaną tylko aplikacje KDE
  (Dolphin, Kate, Okular).
- **„Sklep KDE w tej chwili nie odpowiada”.** To awaria po stronie sklepu;
  spróbuj później albo kliknij **🔄 Odśwież katalog**.
- **Nie instaluje się z AUR.** Potrzebny jest program do budowania pakietów
  paru albo yay. Wyszukiwanie w AUR zaczyna działać od kilku liter.
- **„Motyw w przestarzałym formacie Plasma 5”.** Plasma 6 takiego motywu nie
  stosuje – potrzebna jest wersja motywu dla Plasma 6.
- **Nie można usunąć aktywnego motywu.** Najpierw włącz inny. Motywów
  systemowych (z pakietów) Rexon też nie usuwa – znikają razem ze swoim
  pakietem.
- **Po efekcie ekranu coś jest nie tak.** Nie klikaj niczego przez 15 sekund
  – efekt zniknie sam. Później – **Przywróć poprzedni stan** w sekcji „Efekty
  ekranu”.
- **Motyw ekranu logowania nie działa.** Motywy tej sekcji są dla SDDM. Jeśli
  ekran logowania pokazuje inny program, Rexon napisze o tym nad kafelkami;
  główny można wybrać w bloku **Menedżer logowania**.
- **Panele się zepsuły po motywie globalnym.** Zdarza się to tylko wtedy, gdy
  była włączona pozycja „Układ pulpitu i widżetów”. Kliknij
  **Przywróć stan sprzed „…”**; w KDE Plasma, MATE i XFCE można zawczasu
  zrobić kopię panelu na karcie „Środowiska graficzne” („🛟 Zapisz panel”).
