#!/bin/bash
# Called from run_de.sh (INNER=inner_recover.sh BIN=…/examples/de_matrix_stand)
# inside its own bus and private HOME: read the desktop defaults, "break" the
# look by the same paths the buttons use, run the emergency rollback
# (`recover`, root steps refused), read again. Expect: after == before.
C=$XDG_CONFIG_HOME
st() { echo; echo "### $*"; timeout -k 2 120 "$BIN" "$@" 2>&1 | sed 's/^/    /'; }
gs() { printf '  gsettings %s %s = %s\n' "$1" "$2" "$(timeout 5 gsettings get "$1" "$2" 2>&1)"; }
xq() { printf '  xfconf %s %s = %s\n' "$1" "$2" "$(timeout 5 xfconf-query -c "$1" -p "$2" 2>&1)"; }
ini() { printf '  ini %s: %s\n' "${1#$H/}" "$(grep -h "^$2=" "$1" 2>/dev/null | tr '\n' ' ')"; }

native() {
  sleep 1
  case $DE in
    gnome|budgie)
      for k in gtk-theme icon-theme cursor-theme font-name monospace-font-name color-scheme; do gs org.gnome.desktop.interface $k; done
      gs org.gnome.desktop.wm.preferences theme
      gs org.gnome.desktop.wm.preferences button-layout
      gs org.gnome.desktop.wm.preferences titlebar-font
      gs org.gnome.desktop.wm.preferences titlebar-uses-system-font ;;
    cinnamon)
      for k in gtk-theme icon-theme cursor-theme font-name; do gs org.cinnamon.desktop.interface $k; done
      gs org.cinnamon.theme name
      gs org.cinnamon.desktop.wm.preferences theme
      gs org.cinnamon.desktop.wm.preferences button-layout
      gs org.cinnamon.desktop.wm.preferences titlebar-font
      gs org.cinnamon.desktop.wm.preferences titlebar-uses-system-font ;;
    mate)
      for k in gtk-theme icon-theme font-name monospace-font-name gtk-decoration-layout; do gs org.mate.interface $k; done
      gs org.mate.peripherals-mouse cursor-theme
      gs org.mate.Marco.general theme
      gs org.mate.Marco.general button-layout
      gs org.mate.Marco.general titlebar-font
      gs org.mate.Marco.general titlebar-uses-system-font ;;
    xfce)
      for p in /Net/ThemeName /Net/IconThemeName /Gtk/CursorThemeName /Gtk/FontName /Gtk/MonospaceFontName; do xq xsettings $p; done
      xq xfwm4 /general/theme; xq xfwm4 /general/button_layout; xq xfwm4 /general/title_font ;;
    sway|hyprland|niri)
      for k in gtk-theme icon-theme cursor-theme font-name; do gs org.gnome.desktop.interface $k; done
      ini $C/gtk-3.0/settings.ini gtk-theme-name
      ini $C/gtk-3.0/settings.ini gtk-icon-theme-name
      ini $C/gtk-3.0/settings.ini gtk-cursor-theme-name
      ini $C/gtk-3.0/settings.ini gtk-font-name
      [ -f $C/environment.d/rexon-cursor.conf ] && echo "  env-cursor: есть" || echo "  env-cursor: нет"
      for f in $C/sway/config $C/hypr/hyprland.conf $C/hypr/hyprland.lua $C/niri/config.kdl; do
        [ -f "$f" ] && printf '  %s: блок Rexon %s\n' "${f#$H/}" "$(grep -c 'Rexon: cursor' "$f")"
      done ;;
  esac
}

case $DE in
  sway) mkdir -p $C/sway && cp /etc/sway/config $C/sway/config 2>/dev/null ;;
  niri) mkdir -p $C/niri && cp /usr/share/doc/niri/default-config.kdl $C/niri/config.kdl 2>/dev/null ;;
esac

echo "=== ДО (стандарт стола)"; native > $H/recover-before-$$.txt; cat $H/recover-before-$$.txt

st gtk Adwaita-dark
st icons breeze-dark
st cursor capitaine-cursors
st font-system "DejaVu Serif,13"
st font-mono "DejaVu Sans Mono,14"
st font-title "DejaVu Serif,15"
case $DE in
  xfce) st section xfwm4 Daloa ;;
  mate) st section marco BlueMenta ;;
esac
echo; echo "=== СЛОМАНО"; native

st recover
echo; echo "=== ПОСЛЕ отката"; native > $H/recover-after-$$.txt; cat $H/recover-after-$$.txt

echo; echo "=== СРАВНЕНИЕ ДО/ПОСЛЕ"
if diff $H/recover-before-$$.txt $H/recover-after-$$.txt; then echo "СОВПАДАЕТ"; else echo "РАСХОДИТСЯ"; fi
rm -f $H/recover-before-$$.txt $H/recover-after-$$.txt
