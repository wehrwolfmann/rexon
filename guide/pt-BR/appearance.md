[English](../en/appearance.md) | [Русский](../ru/appearance.md) | [Deutsch](../de/appearance.md) | [简体中文](../zh-CN/appearance.md) | [Français](../fr/appearance.md) | [Español](../es/appearance.md) | [Українська](../uk/appearance.md) | [Polski](../pl/appearance.md) | Português (Brasil)

# Aparência

Aqui você muda o visual do computador: temas, cores, ícones, cursores, fontes,
decorações de janela, animações, tela de login e tela de inicialização. O Rexon
mostra só o que realmente funciona no seu ambiente gráfico e diz claramente
onde cada seção vai fazer efeito: no próprio ambiente gráfico, em todos os
programas ou só em alguns. Você pode pegar temas novos na KDE Store, no AUR,
no Cinnamon Spices ou instalar a partir de um arquivo que já está no
computador.

![Aba "Aparência": barra lateral com os grupos de seções à esquerda, blocos dos temas ativos à direita](../images/appearance-overview.png)

## Como a aba é organizada

À esquerda fica a barra lateral com as seções; à direita, o conteúdo da seção
escolhida. Acima do conteúdo:

- **Pesquisa**: procura por nome, autor e etiquetas.
- **Loja:**: de onde vêm os temas novos: **KDE Store**, **AUR** ou
  **Todos** (os dois em uma única lista). Nas seções do Cinnamon, no lugar
  disso aparece o catálogo do Cinnamon Spices, o mesmo das configurações do
  próprio Cinnamon.
- **Ambiente atual:**: para qual ambiente gráfico a aparência é mostrada.
  Normalmente ele é detectado sozinho pela sessão atual. Você pode escolher
  outro ambiente, por exemplo para separar temas com antecedência para um
  ambiente para o qual pretende mudar. Os ambientes lado a lado (Hyprland,
  Sway, niri) ficam reunidos em um único item: o conjunto de temas deles é o
  mesmo.
- **Ordenação**: "🆕 Novos", "⬇️ Mais baixados", "⭐ Mais bem avaliados",
  "🔤 Ordem alfabética".
- **Instalar de um arquivo…**: instala um tema que já está no computador.
- **🔄 Atualizar o catálogo**: carrega a lista de novo.

Na seção, primeiro vêm os temas já instalados e, abaixo, os itens da loja.
Embaixo ficam os botões "← Anterior" e "Próxima →" para passar as páginas.

### Visão geral

O primeiro grupo da barra lateral é "Visão geral". Essas seções não estão
presas a um único tipo de aparência:

- **Ativos**: tudo o que está ativado agora: tema, ícones, cursor, tela de
  inicialização, efeitos de janela e assim por diante.
- **Baixados**: o que você mesmo instalou.
- **Do sistema**: o que veio junto com o sistema e os pacotes.
- **Favoritos**: temas marcados com o botão "☆ Favorito".
- **Populares** e **Novos**: a vitrine da loja com o que mais sai para o seu
  ambiente gráfico: ícones, cursores, temas GTK, papéis de parede e mais.

### Grupos de seções

As outras seções ficam divididas em grupos. O título do grupo responde à
pergunta "onde isso vai fazer efeito":

- **Ambiente gráfico "…"**: a aparência nativa do ambiente escolhido no campo
  "Ambiente atual".
- **Para todos os programas**: o que todos os programas aproveitam: ícones,
  cursores, temas GTK, fontes, sons, papéis de parede.
- **Programas Qt e KDE**: aparece fora do KDE e do LXQt. Aqui ficam as cores e
  o estilo de programas como VLC, qBittorrent, Krita e Dolphin. O próprio
  ambiente gráfico não muda.
- **Widgets da área de trabalho**: widgets do Plasma, desklets do Cinnamon e
  widgets do Conky (relógio, clima, sensores do sistema; o Conky funciona em
  qualquer ambiente gráfico).
- **Sistema: inicialização e login**: a tela de login e a tela que aparece ao
  ligar o computador. Elas são comuns a todos os ambientes gráficos deste
  computador.

Se não houver uma seção para o seu ambiente gráfico, o Rexon não a mostra. E
se você abrir uma seção que não funciona no ambiente escolhido, em vez de uma
prateleira vazia você verá a explicação do motivo e a sugestão de escolher
outra seção à esquerda.

### Bloco do tema

Cada tema tem um bloco com imagem, nome e botões:

- **Instalar**: baixa e instala o tema da loja;
- **🎨 Aplicar**: ativa um tema já baixado;
- **✅ Aplicado**: o tema está ativo agora (clicar aplica de novo);
- **▶️ Ativar** / **⏸️ Desativar**: em complementos: efeitos e scripts do
  KWin, extensões e miniaplicativos;
- **▶️ Iniciar** / **⏹️ Parar**: em widgets do Conky;
- **☆ Favorito**: marca o tema;
- **🗑️**: remove.

Clicar na imagem abre a página do tema: capturas de tela (as setas ◀️ ▶️
passam as imagens, um clique abre a imagem em tela cheia), descrição,
avaliação, número de downloads, comentários e os botões **🌐 Abrir no site** e
**🔗 Copiar link**. Para voltar: **← Voltar ao catálogo**.

![Página de um tema da loja: capturas, descrição e o botão "Instalar"](../images/appearance-detail.png)

## Seções

### Temas globais

Um tema global é um conjunto pronto com tudo de uma vez: cores, estilo dos
aplicativos, decorações de janela, ícones, cursores, tela de apresentação e,
às vezes, o layout dos painéis. Acima dos blocos ficam o botão
**Salvar a aparência atual…** e o bloco **Claro e escuro** (veja abaixo).

Clique em "🎨 Aplicar" em um tema e abre a janela "Aplicar "…"?". Ali você vê
o que exatamente o tema vai instalar. O botão **Escolher o que aplicar…** abre
a lista detalhada: você pode desmarcar o que não quer mudar.

![Janela de aplicação do tema global com a lista detalhada das partes](../images/appearance-global-apply.png)

O item **Layout da área de trabalho e dos widgets** vem desmarcado por
padrão. Se você marcá-lo, o Rexon avisa: o layout vai remover as áreas de
trabalho, painéis, docks e widgets atuais e trocá-los pelos que estão
definidos no tema.

Os temas globais são feitos para o KDE Plasma, mas o Rexon consegue
aplicá-los também em outros ambientes gráficos, por partes, só o que existe
nesse ambiente: cores (para programas Qt), estilo dos aplicativos, ícones,
cursores, fontes e botões da barra de título. O que só existe no Plasma
(painéis, estilo do Plasma, tela de apresentação do Plasma) aparece
desativado na lista, com o motivo ao lado.

### Cores: esquemas de cores, cor de destaque, claro e escuro

No KDE a seção se chama **Esquemas de cores**; nos outros ambientes,
**Cores dos programas Qt** (lá o esquema pinta só os programas Qt e KDE).
Acima dos blocos há o seletor **Tipo:**: "Todos", "Claros", "Escuros".

![Seção "Esquemas de cores": os blocos "Cor de destaque" e "Claro e escuro" acima dos blocos dos esquemas](../images/appearance-colors.png)

**Cor de destaque** é a cor da seleção, das caixas de seleção e dos botões
ativos. Opções:

- **Do esquema de cores** (ou **Como no tema** em outros ambientes): a que
  está definida no esquema;
- **Do papel de parede**: a cor é tirada da imagem da área de trabalho. O
  Rexon a atualiza quando ele mesmo troca o papel de parede; se o papel de
  parede foi trocado sem o Rexon, clique de novo em "Do papel de parede";
- **Cor personalizada**: um dos círculos prontos ou qualquer cor por
  **Escolher cor…**.

Abaixo dos botões está escrito quem recebe a cor no seu ambiente gráfico. Por
exemplo, o GNOME tem só nove cores de destaque, e os programas GTK 4 recebem a
mais próxima. O botão **Restaurar como estava** devolve a cor que estava antes do
Rexon.

**Claro e escuro**: pares de temas para o dia e para a noite. O bloco fica nas
seções "Temas globais" e "Esquemas de cores" no KDE e em "Esquemas de cores" e
"Temas GTK" nos outros ambientes.

1. Marque as partes que devem mudar: tema global (só no KDE), esquema de
   cores, tema GTK, ícones, papel de parede.
2. Para cada uma, escolha a variante clara e a escura.
3. Clique em **Clara**, **Escura** ou **Automaticamente**. No modo
   "Automaticamente", escolha **Do pôr do sol ao nascer do sol** (o local é
   detectado pelo fuso horário ou informado por latitude e longitude) ou
   **Por horário**: "Clara a partir de" e "Escura a partir de".
4. Clique em **Salvar**.

A caixa **Modo claro ou escuro dos aplicativos** também alterna o modo dos
programas que sabem seguir o sistema. No título do bloco recolhido aparece o
que está ativado agora, por exemplo "Claro e escuro: por horário
07:00–19:00".

Um esquema de cores instalado tem, na sua página, os botões **Editar…** (as
cores principais do esquema; se o editor do KDE estiver instalado, ele é que
abre) e **Criar a partir deste…** (um esquema novo baseado neste; o original
fica como está).

### Decorações de janela e botões da barra de título

Cada ambiente tem suas próprias decorações de janela: no KDE,
**Decorações de janela (Aurorae)**; no XFCE, MATE e LXQt (Openbox, labwc),
**Decorações de janela**. No Cinnamon, as decorações são desenhadas pelo tema
GTK.

Os botões da barra de título da janela são configurados no mesmo lugar, na
seção de decorações: o botão **⚙️ Configurações** no topo dela (como a aba
"Botões da barra de título" do módulo "Decorações das janelas" do KDE); para
voltar, **←  Voltar ao catálogo**. No Cinnamon, é a seção
**Tema do Cinnamon**; nos ambientes sem seção própria de decorações (GNOME,
Budgie, Pantheon, COSMIC, Deepin, ambientes lado a lado), é a seção
**Temas GTK**: lá as barras de título são desenhadas pelo tema GTK ou pelos
próprios programas GTK. Nas configurações:

- **Posição dos botões:**: "À direita (como no Windows)" ou "À esquerda (como
  no macOS)";
- os botões podem ser arrastados entre a prateleira e a faixa "Barra de
  título"; sem mouse, escolha um botão e use "Mover para a esquerda", "Mover
  para a direita", "Remover da barra de título", "Adicionar à esquerda",
  "Adicionar à direita";
- **Tamanho da borda da janela:**: de "Sem bordas" até "Colossais";
- no KDE há ainda três caixas: fechar janelas com clique duplo no botão de
  menu, mostrar dicas dos botões e sempre mostrar o botão "Ocultar de
  capturas e gravações de tela";
- **Padrões**: volta ao layout original.

Se o gerenciador de janelas do seu ambiente não tiver algum botão, o Rexon
avisa.

![Botões da barra de título nas configurações da seção de decorações](../images/appearance-windowbuttons.png)

### Estilo dos aplicativos

**Estilo dos aplicativos** (fora do KDE e do LXQt, **Estilo dos programas Qt
(Kvantum)**) mostra em uma única grade os estilos do Qt e os temas do Kvantum.
O seletor acima da grade: "Todos", "Estilos do Qt", "Kvantum". Os temas novos
do Kvantum vêm da KDE Store; os estilos do Qt prontos (Darkly, Lightly,
Klassy), do AUR.

### Ícones, cursores, indicação de inicialização

- **Ícones** e **Cursores**: temas de ícones e do ponteiro. O botão
  **⚙️ Configurações** no topo da seção "Ícones" abre ali mesmo os ícones nos
  menus e nos botões e os rótulos das barras de ferramentas dos programas
  ("Só ícones", "Só texto", "Texto ao lado dos ícones", "Texto abaixo dos
  ícones"); **←  Voltar ao catálogo** volta aos temas. Na seção de cursores há
  o campo **Tamanho:**, o tamanho do ponteiro em pixels. O Rexon o aplica nas
  configurações do ambiente gráfico, nos programas GTK e Qt e na configuração
  do sway, niri ou Hyprland.
- **Indicação de inicialização** (só no KDE): o botão **⚙️ Configurações** no
  topo da seção "Cursores": como o ponteiro e a barra de tarefas mostram que
  um programa está abrindo: ponteiro "Nenhum", "Estático", "Piscante" ou
  "Saltitante", a animação do botão na barra de tarefas e depois de quanto
  tempo pará-la. Onde o ambiente gráfico não tem essa configuração, o botão
  também não aparece.

### Temas GTK

Temas dos programas GTK (Firefox, GIMP, a maioria dos programas do GNOME,
XFCE, MATE e Cinnamon). Nos ambientes GNOME, Cinnamon, MATE e XFCE também há
seções próprias ao lado: **Tema do GNOME Shell**, **Tema do Cinnamon**,
**Tema do LXQt** e outras. Nos ambientes sem animações de janela, o botão
**⚙️ Configurações** no topo da seção abre a caixa **Sem animações**, que vale
para as animações dentro dos programas.

### Fontes e gerenciamento de fontes

A seção **Fontes** (com o ícone 🔤 no grupo "Para todos os programas") traz
fontes da KDE Store. O botão **⚙️ Configurações** no topo dela abre ali mesmo
as fontes do sistema: fontes da interface, do terminal, dos textos pequenos,
das barras de ferramentas, dos menus e dos títulos de janela;
**←  Voltar ao catálogo** volta à loja. Clique no botão da fonte desejada para
escolher a família e o tamanho, ou em **🔤 Alterar todas as fontes…** para
definir uma única fonte para todos de uma vez. Abaixo ficam
**Suavização do texto** (suavização, renderização subpixel, hinting) e
**Forçar DPI das fontes**.

![Configurações da seção "Fontes"](../images/appearance-fonts.png)

O botão **🗂️ Gerenciar fontes…** abre a lista de todas as fontes do
computador:

- uma amostra de cada fonte e a tabela de caracteres dela;
- **➕ Instalar de arquivo…**: para você ou para todos os usuários (no segundo
  caso o Rexon pede a senha de administrador);
- **Remover**: só as fontes que você instalou. As fontes do sistema podem
  apenas ser visualizadas;
- **Desativar** / **Ativar**: esconde a fonte de todos os programas sem
  apagar o arquivo;
- **🔍 Encontrar duplicatas**: estilos de fonte que estão em mais de um
  arquivo;
- grupos de fontes próprios (**➕ Novo grupo…**), ativar e desativar o grupo
  inteiro, exportar o grupo para um arquivo ZIP.

### Papéis de parede e sons

- **Papéis de parede HD**: imagens para a área de trabalho, da loja. O botão
  **⚙️ Configurações** no topo da seção leva a
  **🌫️ Desfoque do papel de parede**: desfoca um papel de parede de imagem
  para que os ícones e as janelas por cima fiquem mais fáceis de ler (controle
  deslizante **Intensidade**, **Desfocar papel de parede**,
  **Remover desfoque**); o original é mantido. Se o computador tiver o
  Razer Axon (no Wine), o campo **Loja:** também oferece **Razer Axon**: os
  papéis de parede baixados nele, com pesquisa por nome ou tag, ordenação e
  filtros como no próprio Axon; clique com o botão direito em um bloco para
  **Aplicar** (em todas as telas), **Abrir local do arquivo** e **Detalhes**.
  Nesse caso, as **⚙️ Configurações** da seção ganham o bloco **Razer Axon**:
  **Preparar os papéis de parede com antecedência** e
  **Restaurar descrições originais**.
- **Plugins de papel de parede** (só no KDE): papéis de parede animados do
  Plasma.
- **Sons**: temas de sons. Você pode ouvir os sons de um tema antes de
  instalá-lo (**🔊 Ouvir antes de instalar**): o tema é baixado para uma pasta
  temporária e nada é instalado. Se os sons do sistema estiverem desativados,
  o Rexon sugere **Ativar**. O botão **⚙️ Configurações** no topo da seção
  leva a **🔔 Sons de eventos** (o tema de sons do ambiente gráfico, ativação
  dos sons de eventos, teste de som) e a **🔊 Sons ambientes**
  (**➕ Adicionar arquivo…** toca um som em repetição, volume,
  **⏹️ Parar todos**, lista do que está tocando). Os sons ambientes continuam
  tocando mesmo depois que você sai da seção.

Papéis de parede animados ficam na aba Wallpaper Engine.

### Animações e efeitos de tela

Estas são as últimas seções do grupo do ambiente gráfico.

- **Animação**: **Sem animações** ou **Velocidade das animações:** de "Lenta"
  a "Rápida", além da escolha dos efeitos: abrir e fechar janelas, minimizar,
  alternar áreas de trabalho, janelas pop-up e assim por diante. Onde o
  gerenciador de janelas não tem animações de janela (MATE, Xfce, LXQt,
  Deepin, sway e outros ambientes lado a lado, exceto Hyprland e niri), a
  seção não existe: a caixa **Sem animações** para os programas fica no botão
  **⚙️ Configurações** da seção "Temas GTK".
- **Efeitos de tela**: a tela como um velho monitor de tubo, uma fita de vídeo
  gasta ou um filme de cinema: "Linhas de varredura", "Tela de tubo (CRT)",
  "Monitor verde", "Monitor âmbar", "Fita VHS", "TV analógica", "Película de
  cinema", "Preto e branco". Controles deslizantes **Intensidade:** e
  **Velocidade do movimento:**. Como a seção funciona no seu ambiente gráfico
  e o que é preciso para isso está escrito no topo (a linha "Requer: …"). Onde
  não há como ativar os efeitos (sway, river, labwc, niri, Budgie, Deepin), a
  seção não existe; no MATE, Xfce e LXQt ela não aparece na sessão Wayland:
  lá os efeitos só funcionam no X11.

![Seção "Efeitos de tela" no MATE](../images/appearance-screeneffects.png)

### Widgets

- **Widgets** (KDE): widgets do Plasma da loja.
- **Desklets do Cinnamon**, **Miniaplicativos do Cinnamon**,
  **Extensões do Cinnamon**, **Ações do Nemo**: do Cinnamon Spices.
- **Widgets do Conky**: relógio, clima, sensores do sistema. O botão deles é
  **▶️ Iniciar** / **⏹️ Parar**, e na página do widget há a caixa
  **Iniciar ao fazer login**.

### Tela de login, tela de bloqueio, telas de inicialização

- **Tela de login**: temas do SDDM. Acima deles fica o bloco
  **Gerenciador de login**: qual programa mostra a tela de login e qual será o
  principal (o novo principal passa a valer depois de reiniciar o computador;
  a sessão atual não é interrompida). Se a tela de login for desenhada pelo
  Plasma Login Manager, ele não tem temas de terceiros, e o Rexon sugere
  **Abrir as configurações da tela de login**.
- **Tela de inicialização (Plymouth)**: o que aparece ao ligar o computador,
  antes do login.
- **Tela de bloqueio** (KDE e Deepin): dois modos: **🔒 Temas completos**
  (só a parte do tema responsável pelo bloqueio é aplicada) e
  **🖼️ Papel de parede da tela de bloqueio** (a imagem de fundo; o visual da
  tela não muda).
- **Tela de apresentação do KDE**: a tela que aparece ao entrar no Plasma.

A tela de login e a tela de inicialização são do sistema: ao instalá-las, o
Rexon pede a senha de administrador. No SteamOS (Steam Deck, Steam Machine)
essas seções ficam fechadas, e o Rexon explica o motivo logo de cara.

### Seções de ambientes gráficos específicos

- KDE: **Estilos do Plasma**, **Alternador de janelas (Alt+Tab)**,
  **Scripts do KWin**, **Efeitos do KWin**: efeitos novos da KDE Store; o
  botão **⚙️ Configurações** no topo da seção ativa e configura os efeitos
  que já vêm no KWin ("Lâmpada mágica", transparência, desfoque e outros),
  com pesquisa e um botão "Configurar…" em cada um.
- GNOME: **Tema do GNOME Shell**, **Extensões do GNOME**.
- MATE: **Layout do painel**: layouts de painel prontos com um clique.

## Como fazer

### Aplicar um tema global por partes

1. Abra **Temas globais**.
2. Clique em **🎨 Aplicar** no tema desejado (ou em **Instalar**, se ele ainda
   não estiver instalado, e depois em "Aplicar").
3. Na janela, clique em **Escolher o que aplicar…**.
4. Desmarque o que você não quer mudar, por exemplo "Ícones" ou "Cursores".
5. Clique em **Aplicar**.

Em outros ambientes gráficos a janela já abre detalhada, e os itens
desativados explicam por que não podem ser levados para lá.

### Salvar a aparência atual

1. Abra **Temas globais**.
2. Clique em **Salvar a aparência atual…**.
3. Digite o **Nome:** (e, se quiser, o **Autor:**).
4. Na lista **O que salvar:**, deixe marcado o que você precisa.
5. Escolha a imagem do bloco: **Fazer uma captura de tela…**,
   **Escolher uma imagem…** ou **Bloco nas cores do tema**.
6. Clique em **Salvar**.

O novo tema aparece na hora entre os blocos. Você pode aplicá-lo aqui ou em
qualquer outro ambiente gráfico, inteiro ou por partes, inclusive no Plasma.

![Janela "Salvar a aparência atual"](../images/appearance-save.png)

### Mudar as cores, a cor de destaque, o modo claro e o escuro

1. Abra **Esquemas de cores** (ou **Cores dos programas Qt**).
2. Clique em **🎨 Aplicar** no esquema desejado.
3. No bloco **Cor de destaque**, escolha **Do esquema de cores**,
   **Do papel de parede** ou **Cor personalizada**.
4. Para que a aparência mude sozinha de dia e de noite, abra
   **Claro e escuro**, escolha os pares de temas e clique em
   **Automaticamente** e em **Salvar**.

### Instalar um tema da loja, do AUR ou de um arquivo

**Da loja:**

1. Abra a seção desejada, por exemplo **Ícones**.
2. No campo **Loja:**, deixe **KDE Store**.
3. Encontre o tema pela pesquisa ou na lista e clique em **Instalar**.
4. Quando a instalação terminar, clique em **🎨 Aplicar**.

![Vitrine "Populares" com os botões "Instalar"](../images/appearance-popular.png)

**Do AUR** (distribuições baseadas no Arch):

1. No campo **Loja:**, escolha **AUR** (ou **Todos**).
2. Digite pelo menos algumas letras na pesquisa.
3. Abra a página do pacote. O Rexon mostra se está tudo certo com ele: se o
   pacote foi abandonado, se está marcado como desatualizado, se o mantenedor
   mudou, se tem poucos votos. O botão **📄 Mostrar PKGBUILD** mostra a
   receita de compilação.
4. Clique em **Instalar**. O pacote é compilado a partir do código-fonte, e
   isso pode levar algum tempo. Para compilar, é preciso ter o paru ou o yay.

**De um arquivo:**

1. Clique em **Instalar de um arquivo…**.
2. Clique em **Escolher arquivos…** ou **Escolher pasta…**.
3. Indique um arquivo compactado, uma pasta ou arquivos avulsos: fontes,
   cursores e ícones do Windows, esquemas de cores, papéis de parede.

O Rexon identifica sozinho o que é e instala na seção certa. Se o tema mudar
uma tela do sistema (login, inicialização), o Rexon pede que você o instale
por aquela seção, onde será pedida a senha de administrador.

### Restaurar como estava

- Depois de aplicar um tema, aparece acima dos blocos a linha
  **"Restaurar como estava antes de "…""**: antes de aplicar, o Rexon salvou o
  que havia. Os programas que já estão abertos podem mostrar a restauração só
  depois de reiniciados ou de um novo login.
- Fora do Plasma, os esquemas de cores têm **Restaurar as cores anteriores**.
- A cor de destaque e os efeitos de tela têm **Restaurar como estava**.
- Nas seções com o botão **Padrões** ("Botões da barra de título",
  "Indicação de inicialização", "Animação" e outras), ele restaura as
  configurações originais.
- Um tema removido com o botão 🗑️ primeiro é só marcado: embaixo, por alguns
  segundos, fica uma linha com o botão **Desfazer**.

### Ativar um efeito de tela

1. Abra **Efeitos de tela**.
2. Escolha um efeito, por exemplo **Tela de tubo (CRT)**.
3. Ajuste **Intensidade:** e **Velocidade do movimento:**. Os efeitos com
   movimento exigem da placa de vídeo o tempo todo; na marca **Parado** a
   imagem não muda e quase não custa nada.
4. Clique em **Aplicar**.
5. Aparece a pergunta "Manter este efeito? Caso contrário, a tela voltará ao
   que era em 15 s.". Clique em **Manter**. Se a tela ficar escura ou
   confusa, não clique em nada: em 15 segundos tudo volta sozinho. O botão
   **Reverter** volta na hora.

Para desligar o efeito, escolha **Desativado** e clique em "Aplicar", ou
clique em **Restaurar como estava**.

## Se algo der errado

- **A seção não aparece na barra lateral.** Isso quer dizer que ela não
  funciona no ambiente escolhido. Confira o campo **Ambiente atual:**: talvez
  o ambiente errado esteja selecionado.
- **O tema foi aplicado, mas o programa continua com o visual antigo.** Os
  programas que já estão abertos muitas vezes só pegam a nova aparência
  depois de reiniciados ou de um novo login.
- **O esquema de cores não chegou aos programas Qt fora do KDE.** O Rexon
  avisa se o qt6ct não estiver instalado: sem ele, só os programas do KDE
  (Dolphin, Kate, Okular) recebem as cores.
- **"A KDE Store não está respondendo agora".** É uma falha do lado da loja;
  tente mais tarde ou clique em **🔄 Atualizar o catálogo**.
- **Não instala do AUR.** É preciso ter um compilador de pacotes, o paru ou o
  yay. A pesquisa no AUR começa a funcionar a partir de algumas letras.
- **"O tema está no formato antigo do Plasma 5".** O Plasma 6 não aplica esse
  tipo de tema; é preciso uma versão do tema feita para o Plasma 6.
- **Não dá para remover o tema ativo.** Ative outro primeiro. Os temas do
  sistema (vindos de pacotes) o Rexon também não remove: eles saem junto com o
  pacote deles.
- **Algo ficou errado depois de um efeito de tela.** Não clique em nada por
  15 segundos: o efeito sai sozinho. Mais tarde, use **Restaurar como estava** na
  seção "Efeitos de tela".
- **O tema da tela de login não tem efeito.** Os temas desta seção são para o
  SDDM. Se a tela de login for mostrada por outro programa, o Rexon escreve
  isso acima dos blocos; você pode escolher o principal no bloco
  **Gerenciador de login**.
- **Os painéis quebraram depois de um tema global.** Isso só acontece se o
  item "Layout da área de trabalho e dos widgets" estava marcado. Clique
  em **Restaurar como estava antes de "…"**; no KDE Plasma, MATE e XFCE você pode
  fazer antes uma cópia do painel na aba "Ambientes gráficos"
  ("🛟 Salvar painel").
