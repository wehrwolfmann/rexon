[English](../en/settings.md) | [Русский](../ru/settings.md) | Deutsch | [简体中文](../zh-CN/settings.md) | [Français](../fr/settings.md) | [Español](../es/settings.md) | [Українська](../uk/settings.md) | [Polski](../pl/settings.md) | [Português (Brasil)](../pt-BR/settings.md)

# Einstellungen

Hier stellen Sie Rexon selbst ein (Sprache, Aussehen des Fensters, Symbol im
Infobereich) und einige Dinge für den ganzen Computer: welcher Dateimanager
Ordner öffnet, welche Programme Dateien standardmäßig öffnen, Hintergründe
aus einem Bild oder Video, Hintergrundgeräusche und Systemklänge. Die
Abschnitte stehen untereinander in einer Liste; manche erscheinen nur dort,
wo sie Sinn ergeben (zum Beispiel der Leistenschutz nur auf Desktops, deren Leiste Rexon sichern kann).

![Der Reiter „Einstellungen“: Sprache, Oberflächen-Skin, Einführung](../images/settings-top.png)

## Was der Reiter enthält

| Abschnitt | Wofür |
| --- | --- |
| 🌐 **Sprache** | Sprache der Fenster, Menüs und Meldungen von Rexon |
| 🎨 **Oberflächen-Skin** | Farben des Rexon-Fensters selbst |
| **Einführung beim ersten Start** | Kurze Hinweise über dem Fenster |
| 🔔 **Symbol im Infobereich** | Das Symbol neben der Uhr und der Autostart |
| 📁 **Dateimanager** | Welches Programm Ordner öffnet |
| 🔧 **Anwendungen schnell wiederherstellen** | Die eigenen Programme des aktuellen Desktops zurückholen |
| 🧩 **Vollständigkeit des Desktops** | Prüfen, ob alles installiert ist, was der Desktop braucht |
| 🎬 **Hintergrundbild (Bild / Video / YouTube / Web)** | Hintergrund aus einer Datei, einem YouTube- oder Vimeo-Video, einer Webseite |
| 📚 **Hintergrundbibliothek** | Hintergrundpakete von Rexon (.rxn) |
| 🪟 **Windows-Designs importieren** | Das Aussehen des alten Windows-PCs übernehmen |
| 🔒 **Schutz der Standardanwendungen** | Verhindert, dass ein neuer Desktop Ihre Programme ersetzt |
| 🛡️ **Leistenschutz** | Kopien von Leisten, Applets und Tastenkürzeln jedes Desktops |
| 🪟 **Erscheinungsbild des Desktops** | Nur mit einem installierten Plasma-Ableger (AeroShell u. Ä.) |

Animation, Schriftarten, Schaltflächen der Titelleiste, Startrückmeldung, Symbole
in Anwendungen, das Weichzeichnen des Hintergrunds, Hintergrundgeräusche
und Systemklänge finden Sie im Reiter „Erscheinungsbild“ – dort, wo sie auch
die KDE-Systemeinstellungen führen.

Haben Sie Ihr Passwort bereits eingegeben, steht oben im Reiter der Streifen
„🔓 Rexon darf das System ändern, bis das Fenster geschlossen wird“.
**„Jetzt entziehen“** nimmt diese Erlaubnis zurück: Beim nächsten Mal fragt
Rexon wieder nach dem Passwort.

## Sprache und Skin ändern

1. Wählen Sie unter **🌐 Sprache** eine Sprache aus der Liste. Der erste
   Eintrag ist „Wie im System“.
2. Die Sprache ändert sich nach einem Neustart von Rexon: Klicken Sie auf
   **„Rexon neu starten“**.
3. Wählen Sie unter **🎨 Oberflächen-Skin** das Aussehen des Fensters:
   „Dunkel (Steam)“ — die Voreinstellung, „Hell“, „Dunkel (Material)“,
   „Synthwave / Neon Space Retro“ oder „System (wie im System)“. Der Skin
   wechselt sofort.

Der Skin ändert nur die Farben des Rexon-Fensters, nicht das Design des
ganzen Desktops. Das Design des Desktops ändern Sie im Reiter
„Erscheinungsbild“.

## Einführung beim ersten Start

Beim ersten Start fragt Rexon „Kurze Einführung anzeigen?“. Die Einführung
dauert etwa eine Minute und zeigt, wo Sie Designs, Hintergründe und das
Erscheinungsbild ändern.

![Die Frage „Kurze Einführung anzeigen?“](../images/settings-tour.png)

- **„Einführung beim ersten Start anzeigen“** schaltet diese Frage ein und
  aus.
- **„Einführung erneut ansehen“** startet die Einführung jederzeit.

## Symbol im Infobereich und Autostart

![Symbol im Infobereich und Dateimanager](../images/settings-tray.png)

Rexon hält ein Symbol neben der Uhr bereit: Hintergründe, Bereiche und
Beenden — ohne das Fenster zu öffnen. Solange das Symbol da ist, versteckt
die Schließen-Schaltfläche Rexon im Infobereich, statt es zu beenden.

- **„Bei der Anmeldung starten“** — Rexon startet bei der Anmeldung im
  Infobereich, ohne das Fenster anzuzeigen.
- **„Symbole und Mauszeiger zum Thema automatisch herunterladen“** — braucht
  ein gewähltes Design Symbole oder einen Mauszeiger, die nicht installiert
  sind, lädt Rexon sie in Ihren Home-Ordner und wendet sie an. Ist die
  Option aus, fragt es vorher. Bei Sätzen, die es nur als Systempakete gibt,
  fragt Rexon immer.

Hat die Sitzung keinen Infobereich, sagt Rexon das: Das Symbol wurde nicht
hinzugefügt, und die Schließen-Schaltfläche beendet das Programm wie gewohnt.

## Dateimanager

Wählen Sie, welches Programm Ordner öffnet — in Rexon und im ganzen System.
**„Automatisch (nach Desktop)“** nimmt den eigenen Dateimanager des
aktuellen Desktops. Neben jedem steht, ob er installiert ist. Klicken
Sie auf **„Dateimanager-Einstellungen anwenden“**. Hyprland und andere
Fenstermanager haben keinen eigenen Dateimanager — jeder aus der Liste
passt.

## Standardanwendungen zurückholen

Nach der Installation eines anderen Desktops können Terminal,
Dateimanager und Texteditor auf deren eigene umgestellt sein.

![Anwendungen schnell wiederherstellen und Vollständigkeit des Desktops](../images/settings-quick-restore.png)

**Schnell:** Klicken Sie unter **🔧 Anwendungen schnell wiederherstellen** auf
**„…-Anwendungen wiederherstellen“** (dort steht der Name Ihres
Desktops, zum Beispiel „MATE-Anwendungen wiederherstellen“).

**Ihre eigenen Programme:** unter **🔒 Schutz der Standardanwendungen**:

1. Setzen Sie **„Schutz aktivieren (empfohlen)“**.
2. Haken Sie an, was geschützt werden soll: Dateimanager, Browser, E-Mail,
   Bildbetrachter, Video, PDF, Archive, Musik, Terminal. Daneben steht,
   welches Programm gemerkt ist.
3. Klicken Sie auf **„📌 Jetzt merken“** — Rexon merkt sich Ihre aktuelle
   Auswahl.
4. Wurden Ihre Programme trotzdem ersetzt, klicken Sie auf
   **„↩️ Zurücksetzen“**.

![Schutz der Standardanwendungen](../images/settings-protection.png)

## Terminalfarben nach einem Designwechsel

Manche Terminals übernehmen Text- und Hintergrundfarbe standardmäßig aus dem
Design. Bei einem ungünstigen dunklen Design kann der Text dunkelgrau auf
Schwarz werden. Deshalb gibt Rexon solchen Terminals nach einem Wechsel von
GTK-Design, globalem Design, Farbschema, hellem/dunklem Modus, Akzentfarbe
oder einem Aussehen „Wie in einer Distribution“ ein eigenes gut lesbares
Farbpaar: hellen Text auf dunklem Grund bei einem dunklen Design, dunklen auf
hellem bei einem hellen.

- **Welche Terminals:** mate-terminal, gnome-terminal und Tilix (sie
  übernehmen standardmäßig die Designfarben), außerdem xfce4-terminal und
  Terminator, wenn dort Farben aus dem Design eingeschaltet sind. Konsole,
  Console, Ptyxis, kitty, Alacritty und andere Terminals mit eigenen Schemata
  bleiben unberührt.
- **Eigene Farben bleiben.** Haben Sie die Farben im Profil selbst gewählt
  und sind sie gut lesbar, behält Rexon sie.
- **Ausschalten:** Entfernen Sie unter **🔒 Schutz der Standardanwendungen**
  den Haken bei **„Themes dürfen die Terminalfarben nicht verderben
  (empfohlen)“**. Standardmäßig ist er gesetzt.
- **Rückgängig machen:** Die alten Terminalfarben merkt sich Rexon zusammen
  mit dem Design. **„Zurück wie vor „…““** im Reiter „Erscheinungsbild“ (oder
  **„↩️ Zurücksetzen“** bei einem Aussehen „Wie in einer Distribution“)
  holt auch sie zurück.

## Kopien der Leiste

**🛡️ Leistenschutz** speichert das Aussehen der Leiste, die Applets und die
Tastenkürzel Ihres Desktops und stellt sie wieder her, wenn nach der
Installation eines anderen Desktops etwas kaputtgegangen ist. Er funktioniert
auf allen Desktops, die Rexon kennt: KDE Plasma, GNOME, Cinnamon, MATE, XFCE,
Budgie, Pantheon, LXQt, COSMIC, Deepin, Wayfire, Hyprland, Sway, niri und
river.

1. Klicken Sie auf **„📦 Sicherung erstellen“**. Der Hinweis über der
   Schaltfläche sagt, was auf diesem Desktop kopiert wird.
2. Die Kopien dieses Desktops erscheinen in der Liste „Gespeicherte
   Sicherungen“. Pro Desktop werden bis zu 10 Kopien aufbewahrt; die
   allererste (**„⭐ das Original, vor Rexon“**) wird nie gelöscht.
3. Vor dem Installieren oder Wechseln eines Desktops kopiert Rexon die Leisten
   **aller installierten Desktops** selbst: Meist geht nicht der Desktop
   kaputt, der installiert wird, sondern ein anderer.
4. Ist eine Leiste kaputt, klicken Sie bei der gewünschten Kopie auf
   **„Wiederherstellen“** und bestätigen Sie. Kopien anderer Desktops liegen
   darunter im eingeklappten Block **„Kopien anderer Desktops“**: Auch sie
   lassen sich von hier aus zurückholen, und der Desktop übernimmt die Kopie
   bei der nächsten Anmeldung.

Gut zu wissen:

- GNOME, Budgie und Pantheon lesen einen Teil der Tastenkürzel aus
  gemeinsamen Einstellungen. Holen Sie die Kürzel eines dieser Desktops
  zurück, ändern sich auch die der anderen; Rexon nennt sie in der Rückfrage.
- Unter KDE Plasma sind die Tastenkürzel sofort wieder da. Ließ sich ein
  Kürzel nicht an den laufenden Desktop übergeben, sagt Rexon, wie viele erst
  nach einer erneuten Anmeldung wirken. Unter river gelten die Kürzel immer
  erst nach einer erneuten Anmeldung.
- Unter Deepin starten beim Zurückholen der Tastenkürzel die Dienste des
  Desktops kurz neu: Design, Hintergrund-Diashow und Energieeinstellungen
  können kurz flackern. Rexon warnt vorher.
- Design, Hintergrund, Schriftarten und Farben lässt der Leistenschutz in
  Ruhe: Dafür gibt es eigene Bereiche mit jeweils eigenem „Zurücksetzen“.

## Hintergrund, Klänge und mehr

- **🎬 Hintergrundbild** — **„🖼️ Bild …“** und **„🎬 Video …“** setzen einen
  Hintergrund aus einer Datei (Bilder JPG, PNG, WebP; Videos MP4, WebM, MKV
  und weitere; Flash SWF). Darunter ein YouTube- oder Vimeo-Link
  (**Qualität**, **Modus**: „Online“ oder „Herunterladen“) und
  Web-Hintergründe aus einem Link oder einer HTML-Datei. YouTube braucht das
  Programm yt-dlp: Fehlt es, bietet Rexon die Installation an.
  **„⏹️ Live-Hintergrund stoppen“** entfernt den Live-Hintergrund.
- An derselben Stelle der Hintergrundton: Lautstärke, „Stummschalten, wenn
  eine andere Anwendung Ton abspielt“ und „Hintergrund anhalten, wenn er von
  Fenstern verdeckt ist“. Der Ton ändert sich sofort, der Hintergrund muss
  nicht neu angewendet werden.

  ![Der Abschnitt „Hintergrundbild“](../images/settings-wallpaper.png)

- **🪟 Windows-Designs importieren** — **„📥 Designdatei auswählen …“**:
  Designs (.themepack, .theme), visuelle Stile (.msstyles), Symbole,
  Mauszeiger und DreamScene-Videohintergründe. Das fertige Design erscheint
  im Reiter „Erweiterungen“.
- **🧩 Vollständigkeit des Desktops** — **„Prüfen und
  nachinstallieren“** prüft, ob alles installiert ist, was der Desktop
  braucht (Designs, Schriftarten, Erweiterungen), und installiert Fehlendes.
  Das System fragt nach dem Passwort.

## Wenn etwas nicht klappt

- **Die Sprache hat sich nicht geändert.** Klicken Sie auf **„Rexon neu
  starten“** — die Sprache ändert sich erst nach einem Neustart.
- **Kein Symbol neben der Uhr.** Diese Sitzung hat keinen Infobereich. Rexon
  arbeitet als normales Fenster; „Bei der Anmeldung starten“ startet es
  trotzdem bei der Anmeldung.
- **„Autostart konnte nicht geändert werden“.** Die Details stehen im
  Protokoll von Rexon.
- **Nach der Installation eines Desktops sind die Standardprogramme
  andere.** Klicken Sie auf **„…-Anwendungen wiederherstellen“** oder im
  Schutz der Standardanwendungen auf **„↩️ Zurücksetzen“**.
- **„⚠️ Die Hintergrund-Engine wurde nicht geladen – dieser Abschnitt ist
  nicht verfügbar“.** Der Abschnitt Hintergrundbild funktioniert erst, wenn
  die Hintergrund-Engine läuft; öffnen Sie den Reiter Wallpaper Engine und
  sehen Sie nach, was er meldet.
- **Animation oder Schriftarten fehlen.** Sie stehen jetzt im Reiter
  „Erscheinungsbild“ — die Links unten in diesem Reiter führen direkt dorthin.
