[English](../en/wallpaper-engine.md) | [Русский](../ru/wallpaper-engine.md) | [Deutsch](../de/wallpaper-engine.md) | [简体中文](../zh-CN/wallpaper-engine.md) | [Français](../fr/wallpaper-engine.md) | [Español](../es/wallpaper-engine.md) | [Українська](../uk/wallpaper-engine.md) | [Polski](../pl/wallpaper-engine.md) | Português (Brasil)

# Wallpaper Engine

Aqui ficam os papéis de parede animados: cenas, vídeos e papéis de parede da
web do Wallpaper Engine, além de imagens do catálogo gratuito Wallhaven. Você
pode colocar um papel de parede na área de trabalho inteira ou em uma tela
específico, montar uma playlist que troca os papéis de parede sozinha de
tempos em tempos e assinar papéis de parede novos na Oficina Steam direto pelo
Rexon.

A aba é desenhada pelo mecanismo de papéis de parede animados
[waywallen](https://github.com/hypengw/waywallen): as janelas dele estão
embutidas no Rexon do jeito que são, por isso o visual e os textos aqui são
um pouco diferentes das outras abas. O Rexon acrescenta as próprias dicas e
ele mesmo coloca os papéis de parede na sua área de trabalho.

> Para usar papéis de parede da Oficina Steam, você precisa ter **comprado o
> Wallpaper Engine no Steam**: a Oficina só entrega os papéis de parede dele
> para quem tem o programa. Sem a compra, funcionam vídeos e imagens das suas
> próprias pastas e o catálogo Wallhaven.

![A aba Wallpaper Engine: à esquerda o painel de seções, à direita a biblioteca de papéis de parede](../images/wallpaper-engine-library.png)

## O que há na aba

À esquerda fica o painel de seções (o botão "☰" no alto o recolhe, deixando
só os ícones):

- **Papéis de parede** — a sua biblioteca: tudo o que está no computador.
- **Descobrir** — catálogos on-line: **Oficina Steam** e **Wallhaven**.
- **Telas** — as suas telas e o que cada uma delas está mostrando.
- **Status** — se o mecanismo de papéis de parede está funcionando e o que ele
  está desenhando agora.
- Embaixo: **Plugins**, **Configurações** (o comportamento dos próprios papéis
  de parede) e **Sobre**.

Acima da biblioteca ficam a ordenação (por nome, tamanho, data de
modificação), a pesquisa e os botões à direita: **Playlists**, **Ajustes**
(tamanho dos cartões), **Filtros** (por tipo, tags, classificação de
conteúdo), **Gerenciador de bibliotecas** (quais pastas verificar) e
**Atualizar**.

## Em quais ambientes gráficos funciona

O próprio Rexon escolhe como mostrar o papel de parede no seu ambiente — você
não precisa configurar nada:

- **KDE Plasma** — o papel de parede é embutido na área de trabalho do Plasma:
  os ícones e os cliques na área de trabalho funcionam normalmente.
- **Hyprland, Sway, niri, river, COSMIC, Wayfire** — o papel de parede é
  mostrado pelo próprio mecanismo.
- **GNOME e Cinnamon em uma sessão Wayland** — o papel de parede é mostrado
  por uma extensão do Rexon. Se ele não aparecer, ative a extensão e saia da
  sessão e entre novamente.
- **MATE, Xfce, Cinnamon, Budgie, LXQt, LXDE, Pantheon, Deepin e outros
  ambientes em uma sessão X11** — o papel de parede é mostrado pelo player
  próprio do Rexon. Parte dos recursos do mecanismo pode não estar disponível
  aqui. No MATE, os ícones da área de trabalho continuam por cima do papel de
  parede animado se o Caja souber deixar o fundo da área de trabalho
  transparente — o Rexon ativa isso sozinho. Se não souber, os ícones ficam
  ocultos enquanto o papel de parede animado estiver ativo (a aba avisa disso
  em uma linha) e voltam quando o papel de parede é parado.

Em um compositor Wayland que o Rexon não conhece, não haverá papel de parede
animado.

Se o seu ambiente desenha o fundo por conta própria (por exemplo, os shells
Noctalia ou DankMaterialShell), no alto da aba aparece uma faixa com uma
explicação e os botões **"Passar papel de parede ao Rexon"** (desativar o
fundo do shell) e **"Devolver ao shell"** (reativá-lo com a configuração
anterior).

## Como encontrar e aplicar um papel de parede

1. Abra a aba **Wallpaper Engine** → seção **Papéis de parede**.
2. Se a biblioteca estiver vazia, clique em **"Detectar bibliotecas
   automaticamente"**: o Rexon encontra a pasta do Steam e os papéis de
   parede do Wallpaper Engine que já foram baixados. Outra pasta pode ser
   adicionada com o botão **Gerenciador de bibliotecas** → **"Adicionar
   biblioteca"**.

   ![Biblioteca vazia com o botão "Detectar bibliotecas automaticamente"](../images/wallpaper-engine-empty.png)

3. Clique no cartão de um papel de parede. À direita abre o painel de
   detalhes: pré-visualização, descrição, **Modo de preenchimento** (cortar,
   ajustar, esticar, centralizar), rotação, espelhamento e as
   **Propriedades** definidas pelo autor do papel de parede (cor, som,
   velocidade etc.).
4. Se você tiver várias telas, o painel tem a linha **"Aplicar a"** —
   escolha uma tela ou **"Todas"**.
5. Clique em **"Aplicar"**. O próprio Rexon coloca o papel de parede na área
   de trabalho.

![O painel de detalhes do papel de parede com o botão "Aplicar"](../images/wallpaper-engine-details.png)

Enquanto nada aparece ainda na área de trabalho, a seção **Telas** pode estar
vazia e dizer "Os papéis de parede do Wallpaper Engine ainda não aparecem na
área de trabalho…". Isso é normal: depois do primeiro "Aplicar", as telas
aparecem.

## Telas

Na seção **Telas** você vê cada tela e o papel de parede nela. Aqui dá para:

- renomear uma tela (**"Editar tela"**) e escolher o modo de preenchimento
  dela;
- pausar o papel de parede em uma única tela (**"Pausar tela"**);
- juntar várias telas em um **canvas** (**"Criar canvas"**), para que um
  único papel de parede se estenda por todas as telas de uma vez.

![A seção "Telas" antes da primeira aplicação de papel de parede](../images/wallpaper-engine-displays.png)

## Playlists: os papéis de parede trocam sozinhos

1. Na seção **Papéis de parede**, selecione vários cartões: clique com o botão
   direito do mouse (ou com Ctrl pressionado, ou com um toque longo).
2. Embaixo aparece um painel — clique em **"Nova playlist"**, digite um nome e
   clique em **"Criar"**. Para completar uma playlist que já existe, use o
   botão **"Adicionar à playlist"**.

   ![Dois cartões selecionados, embaixo o painel com "Nova playlist"](../images/wallpaper-engine-select.png)

3. Abra a lista com o botão **Playlists** (à direita, acima da biblioteca).
   Cada playlist tem os botões **"Reproduzir playlist"**, **"Editar
   playlist"**, **"Editar papéis de parede"** e **"Excluir playlist"**. Acima
   da lista você escolhe em quais telas reproduzir (**"Todas"** inclui também
   as telas conectadas depois).

   ![A lista de playlists](../images/wallpaper-engine-playlists.png)

4. Em **"Editar playlist"**, escolha o **Modo** — **Sequencial**, **Ordem
   aleatória** ou **Aleatório** — e o **Intervalo de alternância** (horas,
   minutos, segundos). Salve com o ícone de confirmação no alto.

![Edição da playlist: modo e intervalo de alternância](../images/wallpaper-engine-playlist-edit.png)

## Oficina Steam: assinar papéis de parede novos

É preciso ter comprado o Wallpaper Engine no Steam e estar com o cliente Steam
aberto.

1. Abra a seção **Descobrir** e escolha **Oficina Steam** na primeira lista.
2. Clique em **"Entrar no Steam"** e escaneie o código QR com o aplicativo
   Steam para celular. O Rexon não vê nem pede a sua senha do Steam.

   ![Descobrir → Oficina Steam antes do login](../images/wallpaper-engine-discover.png)

3. Depois do login aparece o catálogo. Ordenação: "Mais populares (hoje)",
   "Mais populares (semana)" e assim por diante, "Adicionados recentemente",
   "Mais bem avaliados"; há pesquisa e **Filtros**. O item **"Minhas
   assinaturas"** mostra o que você já assinou.
4. Abra um papel de parede e clique em **"Assinar"**. Quem baixa os arquivos é
   o próprio cliente Steam — deixe-o aberto, e o papel de parede aparece na
   seção **Papéis de parede** automaticamente.
5. Para cancelar, use o mesmo lugar (**"Cancelar assinatura"**) ou o painel de
   detalhes do papel de parede na biblioteca.

Os papéis de parede marcados como 18+ ficam ocultos até você mesmo ativar esse
filtro (o Rexon pergunta de novo para confirmar).

**Wallhaven** é a segunda fonte em **Descobrir**: imagens gratuitas, sem
precisar de login. Uma imagem de que você gostar pode ser salva com o botão
**"Baixar"**.

## Configurações dos papéis de parede

O botão **Configurações**, embaixo no painel de seções, abre as configurações
do próprio mecanismo:

- **Reprodução automática** — o que fazer com o papel de parede quando houver
  qualquer janela, a janela em foco, uma janela maximizada ou em tela cheia,
  quando a sessão estiver bloqueada ou o computador estiver na bateria: nada,
  silenciar o som, pausar ou parar. Assim, jogos e filmes não dividem a placa
  de vídeo com o papel de parede.
- **Áudio** — o volume e "Silenciar quando outros aplicativos estiverem
  reproduzindo áudio".
- **Transição de papel de parede** e a duração dela, **Janelas excluídas** e o
  cache de imagens da rede.

![As configurações do mecanismo de papéis de parede](../images/wallpaper-engine-settings.png)

## Se algo der errado

- **"Iniciando o mecanismo de papel de parede waywallen…" demora muito.** A
  primeira inicialização depois da instalação pode levar um ou dois minutos: o
  mecanismo está se descompactando. Aguarde.
- **"O mecanismo de papel de parede waywallen não iniciou".** Clique em
  **"Tentar iniciar novamente"**. Se não resolver, veja a seção **Status** →
  **Logs**.
- **A biblioteca está vazia, embora você tenha papéis de parede comprados.**
  Verifique se o Steam já os baixou (eles ficam em
  `steamapps/workshop/content/431960`) e clique em **"Detectar bibliotecas
  automaticamente"** ou em **Atualizar**. Se o Steam estiver instalado em um
  lugar fora do padrão, adicione a pasta dele no **Gerenciador de
  bibliotecas** — é preciso a pasta que contém `steamapps`.
- **Assinei, mas o papel de parede não apareceu.** O cliente Steam precisa
  estar aberto — quem baixa os papéis de parede é ele, e não o Rexon.
- **No KDE Plasma aparece no alto um aviso sobre o módulo de papel de parede
  do Plasma.** Clique em **"Instalar a versão do Rexon"** — o Rexon instala o
  módulo adequado.
- **No GNOME ou no Cinnamon o papel de parede não aparece.** Ative a extensão
  do Rexon e saia da sessão e entre novamente.
- **Quem desenha o papel de parede é o shell, e não o Rexon.** Clique em
  **"Passar papel de parede ao Rexon"** na faixa no alto da aba.
