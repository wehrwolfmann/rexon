[English](../en/settings.md) | [Русский](../ru/settings.md) | [Deutsch](../de/settings.md) | [简体中文](../zh-CN/settings.md) | [Français](../fr/settings.md) | [Español](../es/settings.md) | [Українська](../uk/settings.md) | [Polski](../pl/settings.md) | Português (Brasil)

# Configurações

Aqui você configura o próprio Rexon (idioma, visual da janela, ícone na
bandeja do sistema) e algumas coisas gerais para o computador inteiro: qual
gerenciador de arquivos abre as pastas, quais programas abrem os arquivos por
padrão, papel de parede a partir de uma imagem ou de um vídeo, sons de fundo e
sons de eventos. As seções vêm de cima para baixo, em uma única coluna; algumas
só aparecem onde fazem sentido (por exemplo, a proteção do painel só aparece
nos ambientes gráficos cujo painel o Rexon sabe salvar).

![A aba "Configurações": idioma, skin da interface, tour](../images/settings-top.png)

## O que há na aba

| Seção | Para que serve |
| --- | --- |
| 🌐 **Idioma** | O idioma das janelas, menus e mensagens do Rexon |
| 🎨 **Skin da interface** | As cores da janela do próprio Rexon |
| **Tour na primeira execução** | Dicas curtas por cima da janela |
| 🔔 **Ícone na bandeja do sistema** | O ícone perto do relógio e a inicialização automática |
| 📁 **Gerenciador de arquivos** | Qual programa abre as pastas |
| 🔧 **Restauração rápida de aplicativos** | Trazer de volta os programas próprios do ambiente atual |
| 🧩 **Ambiente gráfico completo** | Verificar se está instalado tudo de que o ambiente precisa |
| 🎬 **Papel de parede (imagem / vídeo / YouTube / web)** | Papel de parede a partir de um arquivo, de um vídeo do YouTube ou do Vimeo, de uma página da web |
| 📚 **Biblioteca de papéis de parede** | Pacotes de papéis de parede do Rexon (.rxn) |
| 🪟 **Importar temas do Windows** | Trazer a aparência do seu computador antigo com Windows |
| 🔒 **Proteção dos aplicativos padrão** | Não deixar um ambiente novo trocar os seus programas |
| 🛡️ **Proteção do painel** | Cópias dos painéis, miniaplicativos e atalhos de teclado de qualquer ambiente |
| 🪟 **Aparência do ambiente gráfico** | Só quando há um fork de aparência do Plasma instalado (AeroShell etc.) |

Animações, fontes, botões da barra de título, resposta ao abrir programas,
ícones nos programas, desfoque do papel de parede, sons de fundo e sons de
eventos ficam na aba "Aparência", no mesmo lugar em que as Configurações do
sistema do KDE os mantêm.

Se você já digitou a senha, no alto da aba aparece a faixa "🔓 O Rexon pode
alterar o sistema até a janela ser fechada". O botão **"Revogar agora"**
retira essa permissão: na próxima vez, o Rexon vai pedir a senha de novo.

## Como mudar o idioma e a skin

1. Na seção **🌐 Idioma**, escolha o idioma na lista. O primeiro item é
   "Como no sistema".
2. O idioma muda depois que o Rexon é reiniciado: clique em **"Reiniciar o
   Rexon"**.
3. Na seção **🎨 Skin da interface**, escolha o visual da janela: "Escuro
   (Steam)" — o padrão —, "Claro", "Escuro (Material)", "Synthwave / Neon
   Space Retro" ou "Sistema (como no sistema)". A skin muda na hora.

A skin muda só as cores da janela do Rexon, e não o tema de toda a área de
trabalho. O tema do ambiente gráfico é trocado na aba "Aparência".

## Tour na primeira execução

Na primeira execução, o Rexon pergunta "Mostrar um tour rápido?". O tour leva
cerca de um minuto e mostra onde mudar temas, papéis de parede e aparência.

![A pergunta "Mostrar um tour rápido?"](../images/settings-tour.png)

- A caixa de seleção **"Mostrar o tour na primeira execução"** ativa e
  desativa essa pergunta.
- O botão **"Refazer o tour"** inicia o tour a qualquer momento.

## Ícone na bandeja e inicialização automática

![O ícone na bandeja do sistema e o gerenciador de arquivos](../images/settings-tray.png)

O Rexon mantém um ícone perto do relógio: por ele você acessa os papéis de
parede, as seções e a opção de sair — sem abrir a janela. Enquanto o ícone
estiver lá, o "×" da janela esconde o Rexon na bandeja em vez de fechá-lo.

- **"Iniciar ao fazer login"** — o Rexon vai para a bandeja quando você faz
  login, sem mostrar a janela.
- **"Baixar ícones e cursores para o tema automaticamente"** — se faltarem
  ícones ou cursor ao tema escolhido, o Rexon os baixa para a sua pasta
  pessoal e os aplica. Se você desativar a opção, ele pergunta antes. Para os
  conjuntos que só são instalados como pacotes do sistema, o Rexon sempre
  pergunta.

Se a sessão não tiver bandeja do sistema, o Rexon avisa: o ícone não é
colocado, e o "×" fecha o programa normalmente.

## Gerenciador de arquivos

Escolha qual programa abre as pastas — tanto no Rexon quanto no sistema
inteiro. **"Automático (conforme o ambiente gráfico)"** usa o gerenciador
próprio do ambiente atual. Ao lado de cada um dá para ver se ele está
instalado ou não. Clique em **"Aplicar configurações do gerenciador de
arquivos"**. O Hyprland e outros gerenciadores de janelas não têm um
gerenciador de arquivos próprio — qualquer um da lista serve.

## Como restaurar os aplicativos padrão

Depois que você instala outro ambiente gráfico, o terminal, o gerenciador de
arquivos e o editor de texto podem ser trocados pelos dele.

![Restauração rápida de aplicativos e ambiente gráfico completo](../images/settings-quick-restore.png)

**Rápido:** na seção **🔧 Restauração rápida de aplicativos**, clique em
**"Restaurar aplicativos do …"** (no botão aparece o nome do seu ambiente,
por exemplo "Restaurar aplicativos do MATE").

**Os seus programas:** na seção **🔒 Proteção dos aplicativos padrão**:

1. Ative **"Ativar a proteção (recomendado)"**.
2. Marque o que deve ser protegido: gerenciador de arquivos, navegador,
   e-mail, visualizador de imagens, vídeo, PDF, arquivos compactados, música,
   terminal. Ao lado aparece qual programa foi memorizado.
3. Clique em **"📌 Memorizar agora"** — o Rexon memoriza a sua escolha atual.
4. Se mesmo assim os programas forem trocados, clique em **"↩️ Voltar como
   era"**.

![Proteção dos aplicativos padrão](../images/settings-protection.png)

## Cores do terminal depois de trocar o tema

Alguns terminais pegam, por padrão, as cores do texto e do fundo do tema. Com
um tema escuro malfeito, o texto neles pode ficar cinza-escuro sobre preto.
Por isso, depois de você trocar o tema GTK, o tema global, o esquema de cores,
o modo claro/escuro, a cor de destaque ou um visual de "Visual de
distribuições", o próprio Rexon dá a esses terminais um par de cores legível:
texto claro sobre fundo escuro para um tema escuro, e escuro sobre claro para
um tema claro.

- **Quais terminais:** mate-terminal, gnome-terminal e Tilix (eles usam as
  cores do tema por padrão), e também xfce4-terminal e Terminator — se neles
  estiverem ativadas as cores do tema. Konsole, Console, Ptyxis, kitty,
  Alacritty e outros terminais com esquemas próprios não são alterados.
- **As suas cores não são alteradas.** Se você mesmo escolheu as cores no
  perfil e elas são legíveis, o Rexon as mantém.
- **Como desativar:** na seção **🔒 Proteção dos aplicativos padrão**,
  desmarque **"Não deixar os temas estragarem as cores do terminal
  (recomendado)"**. Por padrão ela vem marcada.
- **Como desfazer:** o Rexon memoriza as cores anteriores do terminal junto com
  o tema. O botão **"Restaurar como estava antes de "…""** na aba "Aparência" (ou
  **"↩️ Restaurar como estava"** em um visual de "Visual de distribuições")
  traz elas de volta também.

## Cópias do painel

A seção **🛡️ Proteção do painel** salva o visual do painel, os
miniaplicativos e os atalhos de teclado do seu ambiente gráfico e os traz de
volta se algo quebrar depois que você instalar outro ambiente. Ela funciona
em todos os ambientes do Rexon: KDE Plasma, GNOME, Cinnamon, MATE, XFCE,
Budgie, Pantheon, LXQt, COSMIC, Deepin, Wayfire, Hyprland, Sway, niri e river.

1. Clique em **"📦 Salvar cópia"**. A dica acima do botão diz o que exatamente
   é copiado neste ambiente.
2. As cópias deste ambiente aparecem na lista "Cópias salvas". São mantidas
   até 10 cópias por ambiente; a primeira de todas — **"⭐ a original, antes
   do Rexon"** — nunca é apagada.
3. Antes de instalar ou trocar de ambiente gráfico, o próprio Rexon faz
   cópias dos painéis de **todos os ambientes instalados** — o que costuma
   quebrar não é o ambiente que está sendo instalado, mas o vizinho.
4. Se o painel quebrou, clique em **"Restaurar"** na cópia desejada e
   confirme. As cópias de outros ambientes ficam mais abaixo, no bloco
   recolhido **"Cópias de outros ambientes"**: também dá para restaurá-las
   daqui — o ambiente aplica a cópia na próxima vez que você entrar nele.

O que é bom saber:

- O GNOME, o Budgie e o Pantheon leem parte dos atalhos de teclado de
  configurações compartilhadas. Se você restaurar os atalhos de um deles, os
  outros também mudam — o Rexon cita quais na pergunta antes de restaurar.
- No KDE Plasma, os atalhos voltam na hora. Se algum atalho não puder ser
  passado para o ambiente em execução, o Rexon diz quantos vão valer depois
  que você entrar novamente. No river, os atalhos sempre só valem depois de
  entrar novamente.
- No Deepin, ao restaurar os atalhos, os serviços do ambiente reiniciam por
  um segundo: o tema, a apresentação de papéis de parede e a energia podem
  piscar. O Rexon avisa antes.
- A proteção do painel não mexe no tema, no papel de parede, nas fontes nem
  nas cores: eles têm as próprias seções e o próprio "Restaurar como estava".

## Papel de parede, sons e outros

- **🎬 Papel de parede** — **"🖼️ Imagem…"** e **"🎬 Vídeo…"** usam como papel
  de parede um arquivo (imagens JPG, PNG, WebP; vídeos MP4, WebM, MKV e
  outros; Flash SWF). Mais abaixo: um link do YouTube ou do Vimeo
  (**Qualidade**, **Modo**: "Online" ou "Baixar") e papel de parede da web
  por link ou a partir de um arquivo HTML. Para o YouTube é preciso o programa
  yt-dlp: se ele não estiver instalado, o Rexon oferece instalá-lo.
  **"⏹️ Parar papel de parede animado"** tira o papel de parede animado.
- Ali também fica o som do papel de parede: volume, "Silenciar quando outro
  programa estiver reproduzindo som" e "Pausar o papel de parede quando ele estiver
  escondido por janelas". O som muda na hora, sem precisar aplicar o papel de
  parede de novo.

  ![A seção "Papel de parede"](../images/settings-wallpaper.png)

- **🪟 Importar temas do Windows** — **"📥 Escolher arquivo de tema…"**: temas
  (.themepack, .theme), estilos visuais (.msstyles), ícones, cursores e
  papéis de parede em vídeo do DreamScene. O tema pronto aparece na aba
  "Extensões".
- **🧩 Ambiente gráfico completo** — **"Verificar e instalar o que falta"**
  verifica se está instalado tudo de que o ambiente precisa (temas, fontes,
  complementos) e instala o que faltar. O sistema vai pedir a senha.

## Se algo der errado

- **O idioma não mudou.** Clique em **"Reiniciar o Rexon"** — o idioma só muda
  depois de reiniciar.
- **Não há ícone perto do relógio.** Esta sessão não tem bandeja do sistema.
  O Rexon funciona como uma janela comum; "Iniciar ao fazer login" vai abri-lo
  mesmo assim quando você fizer login.
- **Não foi possível alterar a inicialização automática.** Os detalhes estão
  no log do Rexon.
- **Os programas padrão mudaram depois da instalação de um ambiente.** Clique
  em **"Restaurar aplicativos do …"** ou em **"↩️ Restaurar como estava"** na
  proteção dos aplicativos.
- **"⚠️ O mecanismo de papéis de parede não carregou — esta seção está
  indisponível".** A seção de papéis de parede não vai funcionar enquanto o
  mecanismo de papéis de parede não iniciar; abra a aba Wallpaper Engine e
  veja o que ela diz.
- **Sumiram as animações ou as fontes.** Agora elas ficam na aba "Aparência" —
  no fim desta aba há links que levam direto para lá.
