[English](README.md) | [Русский](README.ru.md) | [Deutsch](README.de.md) | [简体中文](README.zh-CN.md) | [Français](README.fr.md) | [Español](README.es.md) | [Українська](README.uk.md) | [Polski](README.pl.md) | Português (Brasil)

[![Release](https://img.shields.io/github/v/release/wehrwolfmann/rexon)](https://github.com/wehrwolfmann/rexon/releases/latest) [![CI](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml/badge.svg)](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/wehrwolfmann/rexon)](LICENSE)

# Rexon

![Rexon: um papel de parede animado do Wallpaper Engine aplicado a toda a área de trabalho](.github/screenshots/live-wallpaper.gif)

[![Baixar](https://img.shields.io/badge/Baixar-Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora%20%C2%B7%20openSUSE%20%C2%B7%20Arch%20%C2%B7%20AppImage-2EA043?style=for-the-badge)](#instalação)

O Rexon é um gerenciador de ambientes gráficos gratuito para Linux. Em uma única
janela, ele instala, alterna e remove ambientes gráficos, além de aplicar a eles
temas, extensões e papéis de parede animados — inclusive os papéis de parede do
Wallpaper Engine da sua biblioteca Steam. Ele também foi pensado para o SteamOS
(Steam Deck), onde o sistema é somente leitura.

Ele é para quem quer experimentar outro ambiente gráfico — KDE Plasma, GNOME,
Cinnamon, Hyprland e outros — ou mudar a aparência do atual sem precisar antes
descobrir como se chamam os pacotes de cada um, onde ficam os arquivos de
configuração e as pastas de temas.

O Rexon é escrito em Rust, e a interface, em Qt 6 / QML (via [cxx-qt](https://github.com/KDAB/cxx-qt)).
O programa é jovem: o número da versão ainda é 0.x, e a principal plataforma de
desenvolvimento e testes é o Arch Linux / CachyOS.

⭐ Se o Rexon for útil para você, dê uma estrela no GitHub — assim outras pessoas o encontram mais fácil, e eu sei que o trabalho faz falta.

![Rexon: aplicando um tema global do MATE — toda a área de trabalho muda de aparência](.github/screenshots/global-theme.gif)

<details>
<summary>▶ A aba “Ambientes gráficos” em movimento</summary>
<img src=".github/screenshots/desktops.gif" alt="A aba “Ambientes gráficos” em movimento" loading="lazy">
</details>

<details>
<summary>▶ A aba Steam em movimento</summary>
<img src=".github/screenshots/steam.gif" alt="A aba Steam em movimento" loading="lazy">
</details>

<table>
  <tr>
    <td><img src=".github/screenshots/desktops.png" alt="Lista de ambientes gráficos e detalhes sobre o MATE"></td>
    <td><img src=".github/screenshots/global-themes.png" alt="Rexon: temas globais no MATE — primeiro os temas próprios do ambiente, com pré-visualizações reais"></td>
    <td><img src=".github/screenshots/wallpaper-engine.png" alt="A aba Wallpaper Engine com a biblioteca de papéis de parede animados"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/screen-effects.png" alt="Efeitos de tela com pré-visualizações ao vivo"></td>
    <td><img src=".github/screenshots/conky.png" alt="Catálogo de widgets do Conky"></td>
    <td><img src=".github/screenshots/app-style.png" alt="A seção “Estilo dos aplicativos”: estilos Qt com amostras ao vivo dos controles"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/steam.png" alt="Vídeo de abertura do Steam ao fazer login"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## Guia

Um guia passo a passo de todas as abas — “Ambientes gráficos”, “Aparência”,
“Extensões”, Wallpaper Engine, Steam e “Configurações” — em russo, inglês,
alemão, chinês, francês, espanhol, ucraniano, polonês e português do Brasil:
[guide/](guide/README.md).
Versão em português: [Ambientes gráficos](guide/pt-BR/desktops.md) · [Aparência](guide/pt-BR/appearance.md) · [Extensões](guide/pt-BR/extensions.md) · [Wallpaper Engine](guide/pt-BR/wallpaper-engine.md) · [Steam](guide/pt-BR/steam.md) · [Configurações](guide/pt-BR/settings.md).

## Recursos

**Ambientes gráficos**

- Instalação, troca e remoção de ambientes gráficos: KDE Plasma, GNOME, Cinnamon,
  Xfce, MATE, Budgie, Pantheon, COSMIC, LXQt, Deepin (somente a sessão Treeland,
  experimental, em sistemas baseados no Arch), Hyprland, Sway, niri, River e Wayfire.
  Na instalação, dá para escolher a sessão X11 ou Wayland.
- No Fedora, openSUSE, Debian, Ubuntu e Linux Mint, os ambientes gráficos são
  instalados e removidos pelo PackageKit — o mesmo serviço usado pela “central de
  aplicativos” —, com o progresso exibido na janela do Rexon (no Fedora, exceto os ambientes instalados como grupos de pacotes). Ao remover um
  ambiente, os pacotes de que outros programas precisam continuam no lugar.
- No SteamOS (Steam Deck, Steam Machine), o `/usr` é somente leitura e é
  substituído a cada atualização do sistema, por isso o Rexon instala os ambientes
  gráficos como imagens `systemd-sysext` e não mexe no gerenciador de pacotes.
- Nos compositores “puros” (Sway, Hyprland, niri, River, Wayfire), o Rexon já
  instala um agente do polkit para que as janelas de senha simplesmente apareçam,
  e o River ganha bloqueio de tela.
- Não é possível remover o ambiente gráfico que você está usando agora, nem nada
  sem o qual o sistema não inicializa (veja [O que o Rexon faz com permissões de root](#o-que-o-rexon-faz-com-permissões-de-root)).
- Gerenciador de login: instalação, ativação e troca entre SDDM, Plasma Login
  Manager, GDM, LightDM, LXDM, COSMIC Greeter e outros — com uma forma registrada
  de voltar tudo ao que era.
- Comparação de ambientes gráficos lado a lado (uso de memória, biblioteca de
  interface, compositor, configurações padrão).
- Verificação do ambiente gráfico atual (pacotes faltando, configurações) com
  correção em um clique.
- “Visual de distribuições”: um conjunto completo de aparência pronto (por enquanto
  SteamOS e Garuda Dr460nized), com a opção de voltar ao visual anterior. As partes
  que faltam o Rexon compila sozinho a partir do AUR e, com a opção “Ativar também modo de jogo”
  marcada, também a sessão de jogos do SteamOS.
- Proteção dos seus aplicativos padrão (navegador, terminal, visualizador), que os
  ambientes gráficos costumam redefinir na troca. Ativada por padrão.

**Aparência**

- As opções de aparência das “Configurações do sistema” do KDE Plasma — em cada
  ambiente gráfico compatível, gravadas nas configurações próprias dele: temas
  globais (inteiros ou por partes, e “Salvar a aparência atual…” salva o visual
  atual como tema), esquemas de cores com editor de esquemas, cor de destaque,
  “Claro e escuro” — troca do tema claro e escuro por horário —, estilo dos
  aplicativos, decorações de janela e botões da barra de título, fontes e
  gerenciamento de fontes com grupos de fontes, desfoque do papel de parede, sons
  de eventos e sons de fundo.
- Os temas GTK também são levados aos aplicativos GTK 4 / libadwaita, se o tema
  tiver uma versão para GTK 4, e os cartões de temas mostram controles reais
  desenhados nesse tema.
- Temas para GTK, Qt / Kvantum, ícones, cursores, fontes, botões da janela,
  animações, KDE Plasma, Cinnamon, layouts de painel do MATE e Deepin — do
  catálogo OpenDesktop / Pling, do Cinnamon Spices e do AUR (para pacotes do AUR,
  os sinais de risco são mostrados antes da instalação).
- Ações do Nemo e do Caja (itens próprios no menu do gerenciador de arquivos),
  miniaplicativos do painel do MATE e a seção “Menu de aplicativos” — um botão de
  menu no painel de qualquer ambiente. Um layout pronto do painel do MATE instala
  sozinho os miniaplicativos que faltam.
- Cursores do Windows (`.cur` / `.ani`) com conversão para Xcursor.
- Temas da tela de login (SDDM) e da tela de inicialização (Plymouth); o Rexon
  pode instalar o SDDM e torná-lo a tela de login padrão.
- Widgets do Conky com pré-visualização, um mapa da tela em que você os posiciona
  com o mouse, paleta de cores, exportação para `.rxn` e temas do Conky Studio; no
  Wayland, via XWayland. As partes do widget têm nomes que dizem o que mostram
  (“Hora e sistema”, “Discos e Wi-Fi”) e, se falta um programa para alguma parte,
  o Rexon diz qual é e o instala com o botão “Instalar”. Scripts de instalação
  que vêm com widgets o Rexon nunca executa.
- Descrições e comentários das lojas são traduzidos para o idioma da interface no
  próprio computador, sem tradutores on-line; os modelos de tradução são baixados
  sob demanda.
- Efeitos de tela (linhas de varredura, tubo de imagem, fita de vídeo, película de
  cinema e outros) com pré-visualização ao vivo. O Rexon os ativa na tela inteira
  no Hyprland, no GNOME e no Cinnamon, e no KDE Plasma, no Pantheon e no COSMIC,
  o filtro preto e branco nativo; em outros ambientes, a seção diz honestamente o
  que o compositor permite ali.
- Backups das configurações da área de trabalho e um item de menu de emergência,
  “Restaurar a aparência da área de trabalho” (em qualquer ambiente compatível),
  para o caso de um tema ter quebrado a área de trabalho.
- Extensões do GNOME Shell e do Cinnamon.

**Papéis de parede HD**

A seção “Aparência” → “Papéis de parede HD” — imagens para a área de trabalho.

- Duas lojas: KDE Store e [Wallhaven](https://wallhaven.cc), e no Arch também
  conjuntos de papéis de parede do AUR. Busca, ordenação e, no Wallhaven, filtro
  pela orientação da tela. A imagem é baixada e definida como fundo com um botão.
- “Todos” — KDE Store e Wallhaven em uma única lista (no Arch, mais o AUR). Para
  que dê para ver de onde vem cada imagem, os papéis de parede do Wallhaven têm a
  etiqueta “Wallhaven” no canto, e os pacotes do AUR são marcados com
  “📦 Conjunto · pacote do sistema · senha”.
- Do Wallhaven vêm apenas imagens seguras para o trabalho (SFW). Os comentários
  de uma imagem o Wallhaven só mostra aos seus membros — eles aparecem se você
  entrar na sua conta do Wallhaven direto pelo cartão.
- A visualização ampliada mostra o próprio papel de parede, e não uma miniatura
  esticada: se o arquivo é uma única imagem, o Rexon o baixa e abre o original
  (por exemplo, em 4K). Na instalação, esse arquivo não é baixado de novo.
- Os conjuntos de papéis de parede do AUR mostram as imagens de verdade. Se os
  papéis de parede só existem dentro do arquivo de código-fonte (como no
  `ubuntu-wallpapers`), há o botão “Mostrar imagens” com o tamanho do download:
  o Rexon extrai até seis imagens do arquivo e não instala nada. O segundo quadro
  do cartão do conjunto é uma colagem 2×2 com outros papéis de parede do conjunto.
- Se você tem o Razer Axon instalado no Wine, a biblioteca de papéis de parede
  dele é mais uma fonte nesta seção. O Rexon só a lê.
- Playlist de papéis de parede (botão “⚙️ Configurações” da seção): vídeos,
  páginas web, Flash, imagens de “Papéis de parede HD” e papéis de parede do
  Razer Axon se revezam sozinhos em uma única lista. As linhas mostram miniaturas,
  nomes das obras e a marcação “Na tela agora”; um clique na miniatura abre a
  visualização ampliada. Os papéis de parede do Wallpaper Engine têm a sua própria
  playlist, na aba Wallpaper Engine.

**Extensões**

- Pacotes próprios do Rexon `.rxn` (temas, conjuntos de papéis de parede, fontes,
  ferramentas para a área de trabalho e plugins): instalação a partir de um arquivo
  ou arrastando para a janela, ativação e desativação, remoção. Enquanto nada
  estiver instalado, a página mostra só o botão “＋ Instalar de arquivo” e uma
  ajuda sobre como montar o seu próprio pacote.
- Os temas do Windows são convertidos para Linux na instalação: temas
  (`.themepack`, `.deskthemepack`, `.theme`, `.msstyles`), cursores (`.cur`,
  `.ani`, `.inf`, `.CurXPTheme`) e ícones (`.ico`, `.icl`, `.7tsp`). Os arquivos
  originais do Windows — o tema com todas as suas imagens, os estilos visuais, os
  cursores e os ícones — ficam guardados dentro do pacote, então tudo isso pode ser
  convertido de novo quando o conversor melhorar, sem baixar nada outra vez.
- Para criar a sua própria extensão, veja a
  [referência do formato `.rxn`](docs/rxn-format.md) (em inglês): a estrutura do
  pacote, todos os tipos e onde o Rexon instala cada um.

**Papéis de parede animados**

- Papéis de parede de vídeo, web e de cena, inclusive os papéis de parede do
  Wallpaper Engine que você comprou no Steam. Quem os desenha é o mecanismo
  [waywallen](https://github.com/hypengw/waywallen), e as cenas e os papéis de
  parede web do Wallpaper Engine ficam a cargo do seu plugin
  [Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine).
- Quem coloca os papéis de parede na área de trabalho é o
  [waywallen-display](https://github.com/waywallen/waywallen-display): no KDE
  Plasma, como plugin de papel de parede; nos ambientes gráficos X11 (MATE,
  Cinnamon, Xfce), com o próprio cliente X11. Nos compositores no estilo wlroots —
  Hyprland, Sway, niri — os papéis de parede vão numa camada layer-shell, e no
  GNOME e no Cinnamon com Wayland, por extensões do shell.
- Os papéis de parede de vídeo e web que não são do Wallpaper Engine são mostrados
  no X11 pelo próprio reprodutor de papéis de parede do Rexon. Os botões dentro
  deles podem ser clicados mesmo sob os ícones da área de trabalho.
- Serve qualquer mecanismo waywallen: o embutido no pacote, o do AUR ou o do
  Flathub (`org.waywallen.waywallen`).
- Papéis de parede em Flash (`.swf`) pelo reprodutor [Ruffle](https://ruffle.rs) integrado.
- Vídeos do YouTube e de sites parecidos como papel de parede (opcional, requer `yt-dlp`).

**Steam**

- Um vídeo de abertura depois do login, como no Steam Deck — à sua escolha entre os
  vídeos da sua biblioteca do Steam; os vídeos comprados na Loja de Pontos do Steam
  aparecem primeiro, e o cartão reproduz o seu vídeo quando você passa o mouse.
- Os planos de fundo do seu perfil do Steam como papel de parede.
- “Vitrines do perfil”: o Rexon recorta a sua imagem (PNG, JPG ou GIF animado)
  no formato da vitrine do perfil do Steam, mostra como o perfil vai ficar e guia
  você passo a passo pelo envio. Ele mesmo não envia nada ao Steam.
- “Protetor de tela” para o Steam Big Picture: uma apresentação de slides com a
  arte dos jogos recentes e as suas capturas de tela, ou um logotipo quicando. O
  Rexon o coloca na pasta do Steam, e quem o ativa é você, nas configurações do
  Steam.

**Configurações**

- Idioma e skin da interface do Rexon, ícone na bandeja do sistema, biblioteca
  de papéis de parede.
- Cópias salvas dos painéis, miniaplicativos e atalhos de teclado de cada ambiente
  gráfico (antes de instalar ou trocar de ambiente, o Rexon as faz sozinho), o
  botão que liga e desliga a proteção dos aplicativos padrão e a importação de
  temas do Windows.

**Inicialização automática**

- “Iniciar ao fazer login” funciona em qualquer ambiente, inclusive nos
  compositores em que a inicialização automática comum nem sempre funciona ou não
  funciona de jeito nenhum (Sway, Hyprland, niri, River, labwc, Wayfire): o Rexon
  acrescenta a linha de inicialização à configuração deles e cuida para que o
  programa não seja iniciado duas vezes. Os widgets do Conky são iniciados do mesmo jeito.
- Depois do login, o Rexon verifica se tudo foi iniciado exatamente uma vez,
  corrige o que pode e avisa sobre o resto. Não é preciso configurar nada.
- Ao ser removido, o Rexon apaga as suas entradas de inicialização automática; os
  widgets do Conky continuam sendo iniciados.

**Acessibilidade**

- Cada botão, controle deslizante e cartão tem um nome para o leitor de tela
  (Orca) — tanto nos pacotes quanto no AppImage.
- O contorno de foco só aparece quando você usa o teclado, não depois de um clique
  do mouse.
- A janela cabe também em telas de 1366×768 e 1280×800.

**Segurança do sistema**

- Antes de uma atualização do sistema, o Rexon avisa se a atualização vai instalar
  um conjunto incoerente de pacotes Qt (por causa desse tipo de atualização
  parcial, a tela de login fica preta).
- Se mesmo assim a tela de login não iniciar, em vez de uma tela preta aparece no
  console uma explicação em texto; o mesmo relatório é exibido por `rexon doctor`.

## Sistemas compatíveis

| Plataforma | Situação |
|---|---|
| Arch Linux, CachyOS e outras distribuições baseadas no Arch | Plataforma principal: é aqui que o Rexon é desenvolvido e testado. Veja [Instalação](#instalação). |
| SteamOS (Steam Deck, Steam Machine) | Os ambientes gráficos são instalados como imagens `systemd-sysext`, porque `/usr` é somente leitura e é substituído a cada atualização do sistema. |
| Debian testing, Ubuntu 26.04, Fedora 45, openSUSE Tumbleweed | Pacotes prontos a cada versão; a CI os instala em um contêiner limpo. Veja [Instalação](#instalação). |
| Astra Linux CE, ALT Linux, Simply Linux, ROSA, RED OS, Calculate Linux | O Rexon conhece as particularidades de cada um desses sistemas e instala os ambientes gráficos a partir dos repositórios deles. No Astra Linux SE, o ambiente de software fechado impede a instalação de pacotes não assinados e, sem ele, os repositórios padrão só têm o Fly — é preciso adicionar repositórios do Debian. Os repositórios do OSnova são fechados, então o Rexon não instala ambientes gráficos nele. Ainda não foi testado em máquinas virtuais. |
| Gentoo, Alpine, Void, Solus | O Rexon sabe como instalar programas nesses sistemas, mas isso foi menos testado. Experimente o AppImage. |
| NixOS | O Rexon não instala ambientes gráficos por conta própria: ele fornece um trecho para o `configuration.nix`. |

Tudo é compilado para x86_64. Os pacotes deb, rpm e do Arch precisam do Qt 6.9 ou
mais recente; o AppImage traz o seu próprio Qt e serve para sistemas mais antigos
— por exemplo, o Debian 13, o Ubuntu 24.04 e o Linux Mint 22.

## Instalação

[![Debian testing](https://img.shields.io/badge/Debian_testing-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu_26.04-.deb-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Fedora 45](https://img.shields.io/badge/Fedora_45-.rpm-51A2DA?style=for-the-badge&logo=fedora&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![openSUSE Tumbleweed](https://img.shields.io/badge/openSUSE_Tumbleweed-.rpm-73BA25?style=for-the-badge&logo=opensuse&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Arch Linux / CachyOS](https://img.shields.io/badge/Arch_Linux_%7C_CachyOS-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/rexon)
[![AppImage](https://img.shields.io/badge/Outros_sistemas-AppImage-4B5563?style=for-the-badge&logo=appimage&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)

Os botões levam à página da versão mais recente (o botão do Arch, à página do
pacote no AUR): baixe o arquivo para o seu sistema e execute o comando na pasta
onde ele foi salvo. Nos pacotes para Debian, Ubuntu, Fedora e openSUSE, o
mecanismo de papéis de parede animados (`waywallen` e Open Wallpaper Engine) já
vem incluído. No Arch, o Rexon é instalado do AUR junto com o mecanismo — o
comando está abaixo.

**Qual arquivo baixar**

| Sistema | Arquivo |
|---|---|
| Arch Linux, CachyOS e outros sistemas baseados no Arch (o mecanismo vem do AUR, comando abaixo) | `rexon-*-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_*+forky_amd64.deb` |
| Ubuntu 26.04 e suas variantes oficiais (Kubuntu, Xubuntu etc.) | `rexon_*+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-*.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-*.tw.x86_64.rpm` |
| Debian 13, Ubuntu 24.04, Linux Mint 22 e qualquer outro sistema | `Rexon-*-x86_64.AppImage` |
| Computadores ARM64 (aarch64), se a versão tiver um arquivo para a sua arquitetura | `Rexon-*-aarch64.AppImage` |

Um pacote serve apenas para a versão do sistema para a qual foi compilado: cada um é compilado com o Qt dessa versão. Por isso o pacote do Debian testing não se instala no Debian 13.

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

**Arch Linux / CachyOS** — o Rexon está no [AUR](https://aur.archlinux.org/packages/rexon).
Um assistente do AUR (`paru`, `yay` ou qualquer outro) o instala junto com o mecanismo:

```sh
paru -S rexon
```

Se você usa o Rexon no Arch, vote no [pacote do AUR](https://aur.archlinux.org/packages/rexon) — é pelos votos que ele entra em repositórios pré-compilados como o Chaotic-AUR.

Também dá para instalar o arquivo da versão — nesse caso, o mecanismo do AUR é
instalado à parte:

```sh
paru -S waywallen open-wallpaper-engine
sudo pacman -U ./rexon-*-x86_64.pkg.tar.zst
```

Se você tem o `waywallen-bin` instalado, o Rexon funciona com ele, mas o `rexon`
e o `open-wallpaper-engine` do AUR não se instalam junto com ele: eles exigem o
`waywallen` com número de versão, e o `waywallen-bin` não o declara. Nesse caso,
substitua o `waywallen-bin` pelo `waywallen`. No Plasma, o plugin de papel de
parede `plasma-wallpaper-waywallen` o Rexon instala sozinho. O código mais recente
do `main` é o pacote `rexon-git`; veja
[Compilar a partir do código-fonte](#compilar-a-partir-do-código-fonte).

**Outros sistemas — AppImage**

```sh
chmod +x Rexon-*-x86_64.AppImage
./Rexon-*-x86_64.AppImage
```

Para atualizar o AppImage, use o AppImageUpdate ou o Gear Lever. O leitor de tela
(por exemplo, o Orca) funciona tanto com os pacotes quanto com o AppImage.

**Verificação do arquivo.** A versão traz um único arquivo `SHA256SUMS` para todos
os seus arquivos; baixe-o para a mesma pasta e execute
`sha256sum -c SHA256SUMS --ignore-missing` — cada arquivo baixado deve mostrar `OK`. A tag da versão é assinada com a chave
`B4505C7C7841ECC12D7A0E9D0083083C32159A72`.

## Compilar a partir do código-fonte

No Arch Linux / CachyOS, instale as dependências de compilação (a lista repete
`makedepends` e `depends` do [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD)):

```sh
sudo pacman -S --needed base-devel git rust protobuf gettext \
    qt6-base qt6-declarative qt6-websockets qt6-multimedia qt6-svg qt6-webengine \
    qt6-grpc qt6-shadertools layer-shell-qt wayland libglvnd mpv alsa-lib \
    vulkan-icd-loader openssl polkit pacman-contrib cmake ninja \
    jre-openjdk-headless
```

O Java só é necessário na compilação: com ele, o reprodutor de Flash compila suas
classes ActionScript.

Depois, compile. Todos os comandos do cargo são executados a partir do diretório `rust/`:

```sh
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/rust
cargo build-app       # núcleo + janela + suas bibliotecas QML (release)
cargo build-splash    # reprodutor do vídeo de abertura no login (separado de propósito)
cargo test-core       # testes do núcleo, sem Qt
```

> **Não use simplesmente `cargo build --release`.** O workspace define
> `default-members = ["rexon-core"]` para que os testes do núcleo não precisem do Qt,
> por isso um `cargo build` comum compila só o núcleo. Os aliases acima estão
> definidos em [`rust/.cargo/config.toml`](rust/.cargo/config.toml) (o `cargo --list`
> os mostra) e só funcionam se o cargo for executado a partir de `rust/`.

A aba Wallpaper Engine precisa ainda de três módulos QML, que são compilados com o
CMake. Os scripts em `tools/` os colocam em `~/.local/share/rexon/qml_modules`:

```sh
tools/build_qml_material.sh
tools/build_qml_control.sh
tools/build_qml_qextra.sh    # requer lito >= 0.8.11, clang, lld (AUR: lito ou lito-bin)
```

Você também pode compilar por conta própria o pacote da versão para Arch Linux /
CachyOS: o [`packaging/rexon/`](packaging/rexon/) é compilado a partir da tag
assinada da versão, e o `makepkg` confere a assinatura dela com a chave acima.
Importe a chave uma vez e compile (o `lito` só é necessário na compilação):

```sh
curl -s https://github.com/wehrwolfmann.gpg | gpg --import
paru -S waywallen open-wallpaper-engine lito
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/packaging/rexon
makepkg -si
```

Sem um assistente do AUR, compile cada um dos três da mesma forma, o `waywallen`
antes do `open-wallpaper-engine`:
`git clone https://aur.archlinux.org/<nome>.git && cd <nome> && makepkg -si`.

Para obter tudo de uma vez — os módulos, os auxiliares privilegiados e as
políticas do polkit deles —, é melhor compilar o pacote (os pacotes do mecanismo
acima também são necessários aqui):

```sh
cd packaging/aur
makepkg -si
```

## Execução

A partir da árvore de código-fonte:

```sh
rust/target/release/rexon-main-window
```

Depois da instalação pelo pacote, o comando é `rexon`. Parâmetros úteis:

- `rexon --tray` — iniciar na bandeja do sistema, sem janela;
- `rexon --page=<name>` — abrir a página desejada;
- `rexon doctor` — exibir um relatório sobre a tela de login e a sessão, sem Qt
  (útil em um console de texto).

Para executar o Rexon em outro idioma, defina `LANGUAGE`, por exemplo
`LANGUAGE=de rust/target/release/rexon-main-window`, ou escolha o idioma nas
“Configurações”.

Ao executar a partir da árvore de código-fonte, os auxiliares privilegiados não
estão instalados, por isso as alterações no sistema passam pelo `pkexec` comum e a
senha é pedida toda vez.

## O que o Rexon faz com permissões de root

O próprio Rexon sempre roda com o seu usuário. Tudo o que exige root passa por um
pequeno conjunto de programas auxiliares: eles são iniciados via `pkexec` sob ações
nomeadas do polkit e executam apenas operações de uma lista fechada. Esta seção
descreve com precisão que auxiliares são esses e o que eles se recusam a fazer.

A exceção são o Fedora, openSUSE, Debian, Ubuntu e Linux Mint: se o serviço
PackageKit estiver em execução no sistema, é ele que instala e remove ambientes
gráficos, shells e gerenciadores de login, e a senha é pedida pelo polkit para a
ação própria do PackageKit, não pelos auxiliares do Rexon. Antes, o Rexon faz um
teste da operação, sem senha, e, se ela fosse remover outros pacotes, recusa antes
mesmo de pedir a senha. Os grupos de pacotes do Fedora (por exemplo,
`@kde-desktop-environment`) o PackageKit não sabe instalar — esses ambientes
seguem o caminho de antes, pelos auxiliares.

### O auxiliar de sessão: uma senha por janela

O caminho principal é o `rexon-priv-helper` (ação do polkit `org.rexon.session`).

- Na primeira vez que você faz algo que precisa de root, o Rexon inicia o auxiliar
  uma vez via `pkexec`. A política é `auth_admin` **sem** “keep”: o polkit não
  memoriza a senha. Em compensação, o próprio auxiliar fica ativo enquanto a janela
  estiver aberta, então a senha é digitada uma vez por sessão da janela, e não antes
  de cada operação.
- Enquanto o auxiliar está em execução, as “Configurações” e o menu da bandeja
  mostram o aviso “O Rexon pode alterar o sistema até a janela ser fechada” e o
  botão **“Revogar agora”**.
- A permissão para alterar o sistema é perdida quando:
  1. a janela do Rexon é fechada (inclusive minimizada para a bandeja) ou o Rexon
     é encerrado;
  2. passam 15 minutos sem nenhuma ação privilegiada;
  3. a tela é bloqueada (isso é verificado via `loginctl`);
  4. o computador entra em suspensão.

  Uma operação já em andamento é concluída, as novas são recusadas, e a próxima
  pedirá a senha de novo.
- A janela e o auxiliar se comunicam por um par de sockets fechado. O auxiliar
  verifica se do outro lado está o mesmo usuário que confirmou a senha
  (`PKEXEC_UID`), e a janela se recusa a iniciar o auxiliar se o arquivo ou o
  diretório dele puder ser gravado por alguém além do root.
- A janela envia **operações, não comandos**: por exemplo, “instalar estes pacotes
  da tabela de ambientes gráficos” ou “colocar esta pasta de tema no diretório de
  temas da tela de login”. O comando é montado pelo próprio auxiliar — a partir de
  tabelas embutidas no seu próprio executável. Nenhum argumento pode começar com
  `-` ou conter sintaxe de shell, e os arquivos da sua pasta pessoal são passados
  como descritores de arquivo já abertos, e não como caminhos que o root abriria.
  Os diretórios de destino são constantes no auxiliar.
- A compilação do auxiliar precisa corresponder à da janela: depois de uma
  atualização, o Rexon pede para ser reiniciado, em vez de conversar com outra
  versão.
- Se o auxiliar recusou uma operação, nada é feito, e o Rexon **não** tenta
  repeti-la pelo `pkexec` comum.
- Cada operação é registrada no log do sistema (`journalctl -t rexon-priv-helper`).

### Os auxiliares antigos para tarefas específicas

Algumas operações o auxiliar de sessão ainda não executa (por exemplo, overlays do
Gentoo, reverter forks do Plasma, redefinir o tema do Plymouth ou do SDDM). Elas
passam por quatro auxiliares antigos, cada um com sua própria ação do polkit e a
política `auth_admin_keep` (o polkit lembra a senha por alguns minutos para esse
processo do Rexon):

| Auxiliar | Ação | Finalidade |
|---|---|---|
| `rexon-de-helper` | `org.rexon.de-install` | instalação de um ambiente gráfico da tabela do Rexon |
| `rexon-pkg-helper` | `org.rexon.pkg` | operações do gerenciador de pacotes |
| `rexon-stage-helper` | `org.rexon.stage` | cópia de pastas de temas para `/usr/share` |
| `rexon-system-helper` | `org.rexon.system-install` | temas da tela de login e da tela de inicialização |

Eles têm as mesmas listas de permissões e a mesma lista de “nunca remover” do
auxiliar de sessão. O pacote os instala em `/usr/lib`, e as políticas, em
`/usr/share/polkit-1/actions/`.

**Opcional: sem nenhuma senha.** O assistente da primeira execução oferece uma
regra do polkit (`/etc/polkit-1/rules.d/49-rexon-nopasswd.rules`) que permite aos
administradores em uma sessão local ativa instalar ambientes gráficos da lista do
Rexon sem senha. Ela vem **desativada por padrão**, vale apenas para
`org.rexon.de-install`, e o pacote nunca a instala. Os temas de login e de
inicialização e quaisquer outros programas continuam pedindo a senha. A ação de
sessão `org.rexon.session` nunca entra nessa regra.

### O que pode ser instalado

Os pacotes são instalados apenas a partir das tabelas embutidas no Rexon: ambientes
gráficos e suas partes, gerenciadores de login, dependências dos papéis de parede de
vídeo, shells, Conky, partes do painel do MATE, temas de ícones e de cursores,
conjuntos de “Visual de distribuições”. A janela indica a tabela, e o auxiliar
confere cada nome de pacote com a sua cópia dessa tabela.

**Pacotes do AUR nunca são instalados automaticamente.** Cada compilação do AUR é
você quem inicia; ela roda com o seu usuário via `paru` ou `yay`. O `sudo` deles,
dentro do Rexon, é substituído pelo `rexon-sudo-shim`, que não tem permissões
próprias: ele apenas repassa a chamada do `pacman` ao auxiliar de sessão. O
auxiliar instala só as dependências de compilação que existem nos repositórios
oficiais, e só os pacotes que você pediu para compilar (o nome do pacote ele lê de
cada pacote compilado).

O Rexon nunca executa como root scripts de instalação de terceiros. O `install.sh`
que alguns autores de temas incluem é ignorado. Os únicos scripts de terceiros que o
Rexon chega a executar são os scripts de instalação e remoção de pacotes de
extensão `.rxn` dos tipos `desktop-tool` e `plugin`, e eles rodam com o seu
usuário.

### O que nunca é removido

- **O ambiente gráfico que você está usando agora.** O botão na janela fica
  inativo, e o auxiliar também recusa.
- **Tudo o que é necessário para inicializar e administrar o sistema**: kernels e
  seus headers, firmwares e microcódigo, carregadores de inicialização (GRUB,
  systemd-boot, Limine), geradores de initramfs (mkinitcpio, dracut, booster),
  módulos DKMS, drivers gráficos (NVIDIA, Mesa, Vulkan, `xf86-video-*`), `glibc`,
  `systemd`, `dbus`, `bash`, `coreutils`, gerenciadores de pacotes, `sudo`,
  `polkit`, `openssl` — e o próprio Rexon.
- Ao remover um ambiente gráfico, as dependências dele só são removidas se nada
  mais no sistema precisar delas.
- Um tema da tela de login ou da tela de inicialização que traz código binário
  próprio (por exemplo, um tema do Plymouth que aponta para o seu próprio módulo
  `.so`) é recusado antes mesmo de pedir a senha.
- Em sistemas somente leitura, o Rexon não mexe no gerenciador de pacotes. No
  SteamOS, os ambientes gráficos são montados como imagens `systemd-sysext` em
  `/home/.rexon/sysext`, e o auxiliar para isso fica em `/var/lib/rexon/bin`,
  porque `/usr` é somente leitura.

### Desfazer e restaurar

- **Troca do gerenciador de login:** se não foi possível ativar o novo
  gerenciador de login, o anterior é restaurado. Além disso, o Rexon registra o
  comando com o qual o anterior pode ser restaurado a partir de um console de texto.
- **Falha da tela de login:** enquanto o Rexon estiver instalado, cada
  gerenciador de login tem um complemento do systemd `OnFailure=`
  (`rexon-login-rescue`) que, em vez de uma tela preta, mostra no console uma
  explicação em texto simples.
- **Aparência:** o que o Rexon mudou é desfeito com o botão “Restaurar como estava”.
  O layout dos painéis, os miniaplicativos e os atalhos de teclado de qualquer
  ambiente gráfico podem ser salvos e restaurados na aba “Ambientes gráficos” →
  “Ferramentas” (“Salvar painel” / “Restaurar painel”) e em “Configurações” →
  “Proteção do painel”. Todo ambiente compatível tem o item de menu de emergência
  “Restaurar a aparência da área de trabalho” (`rexon --recover`), que funciona
  mesmo que a janela do Rexon não inicie.
- **Os conjuntos de “Visual de distribuições”** lembram o que mudaram e podem ser
  desfeitos.
- **Os temas da tela de login e da tela de inicialização** podem ser redefinidos
  para os padrões da distribuição.
- **Os forks temáticos do Plasma** (por exemplo, AeroThemePlasma) podem ser
  substituídos pelos pacotes comuns, e depois de uma atualização do Plasma que os
  quebre, o Rexon pode deixar você entrar no sistema sem eles uma vez.

Ao remover o pacote do Rexon, também são removidos os seus auxiliares, as políticas
e as units de recuperação do login (são arquivos que pertencem ao pacote).

## Perguntas e respostas

### Os ambientes gráficos não vão atrapalhar uns aos outros? Por que não um contêiner?

O Rexon instala os ambientes como pacotes comuns dos repositórios da sua
distribuição, pelo gerenciador de pacotes dela (pacman, apt, dnf, zypper ou
PackageKit), do mesmo jeito que a própria distribuição faz. Um contêiner não
serve para um ambiente gráfico: ele precisa da tela de login, dos drivers de
vídeo, dos serviços do systemd, do polkit, do som e da rede, e de dentro de um
contêiner isso funciona mal ou não funciona. Além disso, cada ambiente traria
sua própria cópia do Qt ou do GTK.

A exceção é o SteamOS: lá o `/usr` é somente leitura e é substituído a cada
atualização do sistema, por isso os ambientes são construídos como imagens
`systemd-sysext`.

### E se o Qt ou o GTK for atualizado e outro ambiente esperar a versão antiga?

Dentro de um mesmo repositório isso não acontece: todos os pacotes são
compilados com a mesma versão do Qt e do GTK. Quando o Qt muda, a distribuição
recompila o KDE Plasma, o LXQt e o resto e os publica juntos.

O que quebra é uma atualização que chega pela metade: por exemplo, o `qt6-base`
já é novo e o `qt6-declarative` ainda é antigo, e a tela de login fica preta. Em
sistemas baseados no Arch, o Rexon verifica isso antes da atualização: se
conjuntos de pacotes (módulos do Qt, Plasma) ficariam em versões diferentes, ele
avisa e pode restaurar o conjunto a partir do cache do pacman. Forks de temas do
Plasma do AUR (por exemplo, o AeroThemePlasma) que quebram depois de uma
atualização do Plasma podem ser recompilados pelo Rexon.

### Se eu remover o GNOME, o meu XFCE vai quebrar?

Não. Ao remover um ambiente, o Rexon:

- não deixa remover o ambiente em que você está trabalhando nem os pacotes dele;
- ignora tudo de que o sistema precisa para funcionar e a tela de login
  compartilhada (por exemplo, o `lightdm` do Cinnamon e do Xfce);
- mantém cada pacote de que algo fora do ambiente removido precisa, junto com as
  dependências, então o GTK e as bibliotecas do XFCE continuam lá;
- mostra a lista do que foi ignorado porque outros ambientes precisam. Se tudo
  for compartilhado, o Rexon não remove nada.

Mais em [O que nunca é removido](#o-que-nunca-é-removido).

### Preciso reinstalar o sistema para experimentar outro ambiente?

Não. O novo ambiente é instalado ao lado do atual, a tela de login ganha mais uma
sessão e o Rexon mantém seus aplicativos padrão ao trocar. Um ambiente de que
você não gostou é removido com um botão na aba **Ambientes gráficos**.

## Traduções

A interface é traduzida com o GNU gettext: um único catálogo tanto para o código
em Rust quanto para as páginas QML. O modelo é o [`po/rexon.pot`](po/rexon.pot), e
cada idioma é um arquivo em [`po/`](po/). O idioma base é o inglês; há traduções
para russo, alemão, chinês simplificado, francês, espanhol, ucraniano, polonês e
português do Brasil. Como adicionar um idioma está descrito em
[`po/README.md`](po/README.md); não é preciso mudar o código.

## Agradecimentos

Os papéis de parede animados do Rexon se apoiam no trabalho de outras pessoas:

- **[waywallen](https://github.com/hypengw/waywallen)**, de hypengw — MIT. O
  mecanismo de papéis de parede (um serviço separado); o pacote do Rexon depende do
  pacote `waywallen`, e a compilação com o mecanismo embutido inclui a versão
  oficial dele sem alterações. A aba Wallpaper Engine usa a interface QML do
  waywallen com pequenas modificações, que ficam em
  `data/qt_wallpaper_engine/qml_ui/waywallen/patches/`.
- **[Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine)** —
  GPL-2.0-only. O plugin do waywallen que desenha os papéis de parede de cena e web.
  Ele funciona em processos separados, iniciados pelo serviço do waywallen; o Rexon
  não é vinculado a ele. O pacote do Rexon depende do pacote
  `open-wallpaper-engine`; a compilação com o mecanismo embutido inclui a versão
  oficial sem alterações, junto com o código-fonte completo.
- **[waywallen-display](https://github.com/waywallen/waywallen-display)** — o plugin
  de papel de parede para o KDE Plasma, distribuído sem alterações.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** (MIT / Apache-2.0) — papéis de
  parede em Flash; **[QmlMaterial](https://github.com/hypengw/QmlMaterial)** e
  **[QExtra](https://github.com/hypengw/QExtra)** (MIT) — módulos QML da página de
  papéis de parede; os modelos do **[Mozilla Translations](https://github.com/mozilla/translations)**
  com o crate `fxtranslate` (MPL-2.0) — tradução das descrições dos papéis de parede
  sem internet; **mpv** — o reprodutor do vídeo de abertura.

Os mesmos agradecimentos, com os nomes dos autores, estão também no próprio
programa: menu ☰ → “Sobre”.

A lista completa de componentes de terceiros, suas licenças e o que foi alterado
neles está no arquivo [`NOTICE`](NOTICE).

O Rexon não é afiliado ao Wallpaper Engine, aos seus desenvolvedores nem à Valve,
nem é endossado ou patrocinado por eles. “Steam”, “Steam Deck” e “SteamOS” são
marcas registradas da Valve Corporation; todos os outros nomes de produtos
pertencem aos seus respectivos donos.

## Licença

O Rexon é distribuído sob a [licença Apache 2.0](LICENSE). Copyright 2026
Wehrwolfmann.

Os componentes de terceiros mantêm suas próprias licenças (veja [`NOTICE`](NOTICE));
os componentes sob GPL listados ali são programas separados, distribuídos junto
com o Rexon, e a licença Apache não se aplica a eles.

“Rexon” e o logotipo do Rexon são marcas registradas de Wehrwolfmann; a licença não
dá o direito de usá-los (Apache License 2.0, seção 6).

## Contribuição e segurança

Como compilar, testar e traduzir — em [CONTRIBUTING.md](CONTRIBUTING.md); como
relatar uma vulnerabilidade de forma privada — em [SECURITY.md](SECURITY.md).
