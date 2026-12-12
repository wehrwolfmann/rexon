[English](../en/extensions.md) | [Русский](../ru/extensions.md) | [Deutsch](../de/extensions.md) | [简体中文](../zh-CN/extensions.md) | [Français](../fr/extensions.md) | [Español](../es/extensions.md) | [Українська](../uk/extensions.md) | [Polski](../pl/extensions.md) | Português (Brasil)

# Extensões

Nesta aba ficam os pacotes `.rxn` — o formato próprio de complementos do
Rexon: temas, conjuntos de papéis de parede, fontes, ferramentas para a área
de trabalho e módulos. Você também pode soltar aqui um tema ou cursores do
Windows — o Rexon os converte para o Linux.

As extensões do GNOME Shell e do Cinnamon não são instaladas aqui, e sim na
aba [Aparência](appearance.md), nas seções "Extensões do GNOME" e "Extensões
do Cinnamon".

![A aba "Extensões" sem nada instalado](../images/extensions-overview.png)

## O que há na aba

- **Botões de visualização** "Grade" (⊞) e "Lista" (☰) — cartões com imagem
  ou linhas compactas.
- **＋ Instalar de arquivo** — escolher um arquivo no disco.
- **Pesquisa** — por nome, autor e tags.
- **Filtros por tipo** — "Todos" e um botão para cada tipo que você já tem
  instalado (por exemplo, só temas GTK ou só ferramentas).
- **Linha de contagem** — "Instaladas" e "Ativas".
- **Minhas extensões** — os pacotes instalados. Cada um tem:
  - **▶️ Ativar** / **⏸️ Desativar** — em ferramentas, módulos e complementos
    de ambientes gráficos (scripts e efeitos do KWin, extensões do GNOME,
    miniaplicativos e desklets do Cinnamon, ações do Nemo). Depois da
    instalação eles ficam desativados — quem os ativa é você;
  - **Aplicar** — em conjuntos de papéis de parede;
  - **🗑️ Remover**.

  Um clique no cartão abre a janela "Extensão", com a descrição e o botão
  **📁 Abrir pasta**.
- **⬇️ Instalar** — três maneiras:
  - **Do arquivo** — abrir um `.rxn`, um `.themepack` ou um tema do Windows;
  - **Oficina Steam — em breve** — ainda não funciona, vai chegar mais tarde;
  - **Criar a sua** — um guia rápido de como montar a sua própria extensão.

## Como fazer

### Instalar uma extensão

1. Clique em **＋ Instalar de arquivo** (ou em **Do arquivo**, na seção
   "⬇️ Instalar").
2. Escolha o arquivo `.rxn`.
3. Aguarde a linha "✅ Instalado: …" na parte de baixo da janela.

Tem um jeito ainda mais simples: arraste o arquivo direto para a janela do
Rexon.

### Instalar um tema ou cursores do Windows

Arraste para a janela ou abra com **Do arquivo**:

- temas: `.themepack`, `.deskthemepack`, `.theme`, `.msstyles`;
- cursores: `.cur`, `.ani`, `.inf`, `.curxptheme`;
- conjuntos de ícones: `.7tsp`.

O Rexon os converte em um pacote `.rxn` e instala: o pacote aparece em
"Minhas extensões", e o tema em si, em [Aparência](appearance.md), na seção do
tipo dele. É de lá que você o aplica.

### Encontrar uma extensão

Comece a digitar o nome, o autor ou uma tag na caixa de pesquisa. Para deixar
só um tipo de pacote, clique no botão desse tipo, abaixo da caixa de
pesquisa; "Todos" tira o filtro.

### Ativar ou desativar

Clique em **▶️ Ativar** no cartão — embaixo aparece "▶️ Ativado: …". Para
desativar, use **⏸️ Desativar**. Temas e fontes não têm esse botão: eles
apenas ficam instalados e são aplicados em [Aparência](appearance.md).

### Remover

1. Clique em **🗑️ Remover** no cartão ou na janela "Extensão".
2. Confirme na janela "Remover?". Os arquivos da extensão são apagados de vez.

### Criar a sua própria extensão `.rxn`

Clique em **Criar a sua**. O Rexon mostra um guia rápido: um `.rxn` é um
arquivo ZIP comum com um arquivo `manifest.json` (nome, versão, autor, tipo),
uma imagem para o catálogo e os arquivos da própria extensão. O guia traz um
exemplo de `manifest.json` e a lista de tipos.

![O guia "Criar a sua própria extensão .rxn"](../images/extensions-create.png)

## Se algo der errado

- **"⚠️ Uma instalação já está em andamento".** Aguarde o fim da instalação ou
  da remoção anterior e tente de novo.
- **"⚠️ Erro: …".** O arquivo está corrompido ou não é uma extensão do Rexon.
  O texto depois dos dois-pontos indica o motivo. Se a linha "Instalado" vier
  com ressalvas (por exemplo, não foi encontrado o programa necessário para
  converter o tema do Windows), a extensão foi instalada, mas não por
  completo.
- **"⚠️ Erro ao ativar ou desativar: …".** Não foi possível ativar ou
  desativar a extensão. Muitas vezes ajuda sair da sessão e entrar novamente —
  principalmente no caso de extensões do GNOME e do Cinnamon.
- **Depois de ativar uma extensão, o ambiente gráfico está se comportando de
  um jeito estranho.** Desative-a com o botão **⏸️ Desativar** ou remova-a. Se
  o ambiente quebrou de vez, entre em outro ambiente e clique em
  **🔧 Verificar / Reparar** no cartão do ambiente com problema, na aba
  [Ambientes gráficos](desktops.md).
- **Cuidado com ferramentas e módulos.** Os pacotes desses dois tipos
  executam os próprios scripts de instalação e remoção (em seu nome, sem
  permissões de administrador). Instale-os só de quem você confia.

## Veja também

- [Ambientes gráficos](desktops.md)
- [Aparência](appearance.md) — onde os temas são aplicados e onde ficam as
  extensões do GNOME e do Cinnamon
- [Wallpaper Engine](wallpaper-engine.md)
- [Steam](steam.md)
- [Configurações](settings.md)
- [Índice do guia](../README.md)
