[English](../en/extensions.md) | [Русский](../ru/extensions.md) | [Deutsch](../de/extensions.md) | [简体中文](../zh-CN/extensions.md) | [Français](../fr/extensions.md) | [Español](../es/extensions.md) | [Українська](../uk/extensions.md) | Polski | [Português (Brasil)](../pt-BR/extensions.md)

# Rozszerzenia

Na tej karcie mieszkają pakiety `.rxn` – własny format dodatków Rexon:
motywy, zestawy tapet, czcionki, narzędzia dla środowiska graficznego
i moduły. Tutaj możesz też upuścić motyw lub kursory z Windows – Rexon
przerobi je dla Linuksa.

Rozszerzeń GNOME Shell i Cinnamon nie instaluje się tutaj, lecz na karcie
[Wygląd](appearance.md), w sekcjach „Rozszerzenia GNOME” i „Rozszerzenia
Cinnamon”.

![Karta „Rozszerzenia”, gdy nic jeszcze nie zainstalowano](../images/extensions-overview.png)

## Co jest na karcie

- **Przełączniki widoku** „Siatka” (⊞) i „Lista” (☰) – kafelki z obrazkiem
  albo zwarte wiersze.
- **＋ Zainstaluj z pliku** – wybierz plik na dysku.
- **Wyszukiwanie** – po nazwie, autorze i znacznikach.
- **Filtry według typu** – „Wszystkie” i po jednym przycisku na każdy typ,
  który już masz zainstalowany (np. tylko motywy GTK albo tylko narzędzia).
- **Wiersz liczników** – „Zainstalowano” i „Aktywne”.
- **Moje rozszerzenia** – zainstalowane pakiety. Każdy ma:
  - **▶️ Włącz** / **⏸️ Wyłącz** – przy narzędziach, modułach i dodatkach
    do środowisk (skrypty i efekty KWin, rozszerzenia GNOME, aplety
    i desklety Cinnamon, akcje Nemo). Po instalacji są wyłączone –
    włączasz je sam;
  - **Zastosuj** – przy zestawach tapet;
  - **🗑️ Usuń**.

  Kliknięcie kafelka otwiera okno „Rozszerzenie” z opisem i przyciskiem
  **📁 Otwórz katalog**.
- **⬇️ Zainstaluj** – trzy sposoby:
  - **Z pliku** – otwórz `.rxn`, `.themepack` albo motyw Windows;
  - **Warsztat Steam – wkrótce** – na razie nie działa, pojawi się później;
  - **Utwórz własne** – ściągawka, jak zbudować własne rozszerzenie.

## Jak to zrobić

### Zainstalować rozszerzenie

1. Kliknij **＋ Zainstaluj z pliku** (albo **Z pliku** w sekcji
   „⬇️ Zainstaluj”).
2. Wybierz plik `.rxn`.
3. Poczekaj na wiersz „✅ Zainstalowano: …” na dole okna.

Można też prościej: przeciągnij plik prosto do okna Rexon.

### Zainstalować motyw lub kursory z Windows

Przeciągnij do okna albo otwórz przez **Z pliku**:

- motywy: `.themepack`, `.deskthemepack`, `.theme`, `.msstyles`;
- kursory: `.cur`, `.ani`, `.inf`, `.curxptheme`;
- zestawy ikon: `.7tsp`.

Rexon przerobi je na pakiet `.rxn` i zainstaluje: pakiet pojawi się
w „Moich rozszerzeniach”, a sam motyw – w [Wyglądzie](appearance.md),
w sekcji swojego rodzaju. Stamtąd się go stosuje.

### Znaleźć rozszerzenie

Zacznij wpisywać nazwę, imię autora lub znacznik w polu wyszukiwania. Aby
zostawić tylko jeden rodzaj pakietów, kliknij przycisk wybranego typu pod
polem wyszukiwania; „Wszystkie” usuwa filtr.

### Włączyć lub wyłączyć

Kliknij **▶️ Włącz** na kafelku – na dole pojawi się „▶️ Włączono: …”.
Wyłączanie – **⏸️ Wyłącz**. Motywy i czcionki nie mają takiego przycisku:
są po prostu zainstalowane, a stosuje się je w [Wyglądzie](appearance.md).

### Usunąć

1. Kliknij **🗑️ Usuń** na kafelku albo w oknie „Rozszerzenie”.
2. Potwierdź w oknie „Usunąć?”. Pliki rozszerzenia są usuwane bezpowrotnie.

### Utworzyć własne rozszerzenie `.rxn`

Kliknij **Utwórz własne**. Rexon pokaże ściągawkę: `.rxn` to zwykłe
archiwum ZIP z plikiem `manifest.json` (nazwa, wersja, autor, typ),
obrazkiem do katalogu i plikami samego rozszerzenia. W ściągawce jest
przykładowy `manifest.json` i lista typów.

![Ściągawka „Utwórz własne rozszerzenie .rxn”](../images/extensions-create.png)

## Jeśli coś poszło nie tak

- **„⚠️ Instalacja już trwa”.** Poczekaj na koniec poprzedniej instalacji
  lub usuwania i spróbuj ponownie.
- **„⚠️ Błąd: …”.** Plik jest uszkodzony albo to nie jest rozszerzenie
  Rexon. Tekst po dwukropku podpowie przyczynę. Jeśli w wierszu
  „Zainstalowano” są zastrzeżenia (np. nie znaleziono programu potrzebnego
  do przerobienia motywu Windows), rozszerzenie zainstalowano, ale nie
  w całości.
- **„⚠️ Nie udało się włączyć ani wyłączyć: …”.** Rozszerzenia nie dało się
  włączyć ani wyłączyć. Często pomaga wylogowanie się i ponowne
  zalogowanie – zwłaszcza w przypadku rozszerzeń GNOME i Cinnamon.
- **Po włączeniu rozszerzenia środowisko zachowuje się dziwnie.** Wyłącz je
  przyciskiem **⏸️ Wyłącz** albo usuń. Jeśli środowisko całkiem się
  zepsuło, zaloguj się do innego i kliknij **🔧 Sprawdź / napraw** na karcie
  problematycznego środowiska na karcie [Środowiska graficzne](desktops.md).
- **Ostrożnie z narzędziami i modułami.** Pakiety tych dwóch typów
  uruchamiają własne skrypty instalacji i usuwania (w twoim imieniu, bez
  uprawnień administratora). Instaluj je tylko od osób, którym ufasz.

## Zobacz też

- [Środowiska graficzne](desktops.md)
- [Wygląd](appearance.md) – gdzie stosuje się motywy i gdzie są
  rozszerzenia GNOME i Cinnamon
- [Wallpaper Engine](wallpaper-engine.md)
- [Steam](steam.md)
- [Ustawienia](settings.md)
- [Spis treści przewodnika](../README.md)
