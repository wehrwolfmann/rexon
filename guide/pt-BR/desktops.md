[English](../en/desktops.md) | [Русский](../ru/desktops.md) | [Deutsch](../de/desktops.md) | [简体中文](../zh-CN/desktops.md) | [Français](../fr/desktops.md) | [Español](../es/desktops.md) | [Українська](../uk/desktops.md) | [Polski](../pl/desktops.md) | Português (Brasil)

# Ambientes gráficos

Nesta aba você instala, troca e remove ambientes gráficos. Aqui também dá
para verificar se não falta nada no seu ambiente, comparar os ambientes entre
si e, com um clique, deixar o ambiente parecido com uma distribuição
conhecida.

![A aba "Ambientes gráficos": a lista à esquerda, "Visual de distribuições" e "Ferramentas" no meio, o cartão do ambiente à direita](../images/desktops-overview.png)

## O que há na aba

**Lista de ambientes (à esquerda).** Os ambientes estão divididos em grupos:
"Clássicos" (Cinnamon, XFCE, MATE, GNOME, KDE Plasma, Budgie, Pantheon,
Deepin, COSMIC, LXQt), "Lado a lado (tiling)" (Hyprland, niri, Sway, River) e
"Compositores com efeitos" (Wayfire). Se um ambiente não pode ser instalado
na sua distribuição, isso aparece diretamente na lista.

**Cartão do ambiente (à direita)** — tudo sobre o ambiente escolhido:

- capturas de tela (as setas passam as imagens; a lupa ou um clique na
  imagem a abre em tela cheia);
- o estado: "Instalado", "Não instalado", "Ambiente gráfico atual";
- uma descrição curta e quatro notas: "Memória" (quanto ocupa logo após o
  login), "Processador", "Personalização" e "Jogos";
- quantos pacotes do ambiente já estão instalados, quais faltam e para quais
  saíram atualizações;
- a versão instalada e, se houver, uma mais nova nos repositórios;
- os botões de ação:
  - **📦 Instalar** — em um ambiente que você ainda não tem;
  - **🔄 Trocar** — sair da sessão e entrar neste ambiente;
  - **🔧 Verificar / Reparar** — encontrar e instalar os pacotes que faltam;
  - **🗑️ Remover** — tirar o ambiente do sistema. O ambiente atual não tem
    esse botão;
  - **➕ Adicionar a versão Wayland** — em um ambiente instalado que funciona
    tanto no X11 quanto no Wayland, se a versão Wayland ainda não estiver
    instalada.
- no Hyprland, no niri e no Sway, o bloco **"Shells"**: painéis prontos com
  menu de aplicativos e notificações (Noctalia, DankMaterialShell). Você pode
  instalá-los, entrar com eles ou removê-los.

**🎨 Visual de distribuições (no meio).** O visual completo de uma
distribuição conhecida: por enquanto, "Como no SteamOS" e "Como no Garuda
Linux (Dr460nized)". Quando um visual é aplicado, aparece o botão
**↩️ Restaurar como estava**.

**🧰 Ferramentas (logo abaixo):**

- **⚔️ Comparar ambientes gráficos** — uma tabela com todos os ambientes lado
  a lado;
- **🔧 Verificar meu ambiente** — o mesmo que "Verificar / Reparar", mas para o
  ambiente em que você está trabalhando agora;
- **🛟 Salvar painel** e **↩️ Restaurar painel** — uma cópia do painel, dos
  miniaplicativos e dos atalhos de teclado do ambiente em que você está
  trabalhando, para o caso de as experiências com temas estragarem tudo.
  "Restaurar painel" traz de volta a última cópia; todas as cópias ficam em
  **Configurações → 🛡️ Proteção do painel**.

![Cartão de um ambiente instalado com os botões "Trocar", "Verificar / Reparar" e "Remover"](../images/desktops-installed.png)

## Como fazer

### Instalar um ambiente gráfico

1. Escolha o ambiente na lista à esquerda.
2. Clique em **📦 Instalar**.
3. Na janela "Instalar?", confira o que vai ser instalado. Se o ambiente
   tiver a opção "Como o ambiente gráfico vai funcionar", escolha uma delas
   (veja abaixo).
4. Confirme e digite a senha de administrador quando o sistema pedir.
5. Quando aparecer "Instalação concluída", saia da sessão e escolha o novo
   ambiente na tela de login. Se o ambiente precisar que você reinicie o
   computador, o Rexon avisa na mesma janela.

### Escolher X11 ou Wayland

O Cinnamon, o XFCE, o MATE e o LXQt podem funcionar de duas formas. A escolha
aparece direto na janela "Instalar?", na linha "Como o ambiente gráfico vai
funcionar":

- **X11 — testado e aprovado** — é assim que o ambiente funciona há anos;
  todos os programas e configurações se comportam como devem;
- **Wayland — mais novo** — a imagem fica mais fluida e mais nítida em telas
  de alta resolução. Em alguns ambientes ele ainda é experimental: parte dos
  programas, dos miniaplicativos do painel e das configurações pode não
  funcionar;
- **Wayland — experimental, do AUR** — é assim que aparece o Wayland do MATE:
  ele é compilado a partir do AUR no seu computador, e o Rexon avisa disso
  direto na janela.

A opção recomendada vem marcada com "(recomendado)". Se você escolher o
Wayland, a versão X11 também continua instalada — as duas aparecem na tela de
login. No fim, o Rexon diz qual sessão escolher ao entrar. A versão Wayland
também pode ser adicionada depois, com o botão **➕ Adicionar a versão
Wayland** no cartão.

### Trocar para outro ambiente

1. Escolha um ambiente instalado na lista.
2. Clique em **🔄 Trocar**.
3. Salve os documentos abertos e confirme. O Rexon salva uma cópia das
   configurações do ambiente atual e encerra a sessão.
4. Na tela de login, escolha o novo ambiente.

### Remover um ambiente gráfico

1. Escolha o ambiente e clique em **🗑️ Remover**.
2. Na janela "Remover?", o Rexon mostra qual é o ambiente atual — ele não
   será afetado. Confirme e digite a senha.

Não é possível remover:

- **o ambiente atual** — senão, no próximo login, a tela ficaria preta.
  Primeiro troque para outro ambiente, entre nele e só depois remova;
- **o último ambiente instalado** — primeiro instale outro.

Os pacotes que outros programas também usam continuam no sistema: só é
removido o que mais nada precisa.

### Verificar e reparar um ambiente

Se o ambiente estiver se comportando de um jeito estranho (o painel sumiu, as
configurações não abrem), clique em **🔧 Verificar meu ambiente** em
"Ferramentas" ou em **🔧 Verificar / Reparar** no cartão de qualquer ambiente
instalado. O Rexon confere a lista de pacotes do ambiente e instala os que
faltam. Se o cartão já mostra que faltam pacotes, é esse botão que vai
instalá-los.

### Comparar ambientes

Clique em **⚔️ Comparar ambientes gráficos**. Abre a tabela "Todos os
ambientes gráficos": memória, uso do processador, a base do ambiente e o que
desenha as janelas. Cada linha pode ser expandida. Os botões de "Pares
rápidos" mostram comparações comuns lado a lado (por exemplo, XFCE ↔ KDE).
Para voltar, use o botão **← Ambientes gráficos**.

![Comparação de ambientes gráficos](../images/desktops-compare.png)

### Deixar o ambiente com o visual de uma distribuição

1. No bloco **🎨 Visual de distribuições**, clique em **Aplicar** no visual
   que você quer.
2. O Rexon verifica o que é necessário e mostra uma janela: o que vai mudar, o
   que só será aplicado em parte no seu ambiente e o que não será aplicado.
   No visual do SteamOS dá para escolher o estilo e, se quiser, ativar o modo
   de jogo.
3. Clique em **Aplicar**. Se o visual precisar de programas, o Rexon os
   instala e pede a senha.
4. Mudou de ideia? Clique em **↩️ Restaurar como estava**: a aparência e as
   configurações anteriores voltam. Os programas instalados para o visual
   continuam no sistema; você pode removê-los por conta própria.

![A janela "Aplicar "Como no SteamOS"?" com a lista de mudanças](../images/desktops-looks.png)

## Se algo der errado

- **Depois da instalação, o ambiente não aparece na tela de login.** Saia da
  sessão mais uma vez. Se o Rexon disse que é preciso reiniciar, reinicie o
  computador. No Cinnamon, no XFCE, no MATE e no LXQt, confira qual sessão
  (X11 ou Wayland) você está escolhendo.
- **O ambiente abre sem painel ou com erros.** Entre em qualquer outro
  ambiente ou continue neste e clique em **🔧 Verificar meu ambiente**.
- **Um tema estragou o painel.** Se você clicou antes em **🛟 Salvar painel**,
  clique em **↩️ Restaurar painel**.
- **Você não gostou de um visual de distribuição.** Use o botão
  **↩️ Restaurar como estava** no cartão dele.
- **A janela "Um pacote não recebe mais atualizações".** Ficou no sistema um
  pacote que foi tirado dos repositórios. Se você não o usa, o Rexon pode
  removê-lo; caso contrário, clique em "Agora não".
- **"Ambiente gráfico não identificado".** O Rexon não reconheceu o ambiente
  em que você está trabalhando. Escolha-o na lista à esquerda e clique em
  **🔧 Verificar / Reparar** no cartão dele.
- **É preciso reverter o sistema inteiro.** O próprio Rexon não cria
  snapshots do sistema. Se você tem o snapper com o snap-pac configurado
  (como acontece no CachyOS e em outras distribuições com Btrfs), um snapshot
  é criado automaticamente antes de cada instalação e remoção de pacotes, e
  dá para voltar a ele com as ferramentas do snapper (por exemplo, pelo Btrfs
  Assistant).
- **O painel quebrou depois de instalar ou trocar de ambiente.** Antes de
  instalar e de trocar, o Rexon salva os painéis de todos os ambientes
  instalados; você pode restaurar o que precisar em **Configurações →
  🛡️ Proteção do painel**. Se o novo ambiente tomou o lugar do navegador ou do
  player padrão, veja **Configurações → 🔒 Proteção dos aplicativos padrão**.

## Veja também

- [Aparência](appearance.md) — temas, ícones, cursores, fontes, tela de login
- [Extensões](extensions.md) — pacotes `.rxn` e temas do Windows
- [Wallpaper Engine](wallpaper-engine.md) — papéis de parede animados
- [Steam](steam.md) — vídeo de inicialização ao fazer login e planos de fundo
  do perfil
- [Configurações](settings.md) — backups e opções do Rexon
- [Índice do guia](../README.md)
