# Mundo de Blocos em Rust (o jogo principal)

Esta pasta é o jogo, reescrito em Rust a partir do Java (`src/`). O Java continua no projeto como "versão antiga":
os mundos, as texturas, os sons e as configurações são os mesmos, e as duas versões jogam juntas pela LAN.

- **JOGAR** no launcher (`Mundo de Blocos.exe`) abre esta versão.
  - Quem tem o Rust instalado (https://rustup.rs) e a pasta do código: o launcher compila sozinho quando o código
    muda (a primeira vez demora alguns minutos) e copia o executável novo para `rust/bin`.
  - Quem não tem o Rust: o launcher usa o executável pronto `rust/bin/mundo-de-blocos.exe`, que vem pelo GitHub.
    Não precisa instalar nada.
- **Versão Java (antiga)**, o botão menor do launcher: o jogo Java de sempre (precisa do JDK 21, ou do pacote do
  `empacotar.bat`, que já leva o Java e também esta versão).

## O que é reaproveitado do Java

| O quê | Como |
|---|---|
| Mundos salvos (`worlds/`) | Abre o último mundo jogado no Java, na posição salva, e grava as mudanças no mesmo formato: o que você constrói aqui aparece no Java, e vice-versa. |
| Geração do terreno | Traduzida linha por linha do `World.java`: mesma semente = mesmo mundo, bloco por bloco (conferido com `comparar-geracao.bat`). |
| Blocos | `dados/blocos.txt` é exportado do `Block.java` (`exportar-blocos.bat`): mesmos ids, formas, texturas, caixas, dureza e ferramenta certa. |
| Itens e receitas | `dados/itens.txt`, `itens.png` e `receitas.txt` são exportados do `Items.java`: mesmos nomes, desenhos, ferramentas, comida, armaduras e receitas. |
| Criaturas | `dados/bichos.txt` é exportado do `Mob.java`: os 27 desenhos (com as variações), tamanhos, vidas e velocidades. As criaturas salvas no Java aparecem aqui, e as daqui voltam no Java. |
| Inventário, vida, fome, baús e fornalhas | Lidos e gravados no `meta.properties` no mesmo formato do Java. |
| Texturas | Os mesmos PNGs da pasta `textures/`. |
| Shaders | Copiados do `GLRenderer.java` (céu, nuvens, neblina, luz, água) e o mesmo formato de vértice do `Mesher.java`. |

## O que já funciona

- **Menu inicial** como o do Java: a lista dos mundos da pasta `worlds/` (o último jogado primeiro, com o modo, a
  semente e quando foi jogado), **Jogar**, **Criar novo mundo** (nome, semente opcional, criativo ou sobrevivência,
  nome do personagem), **Excluir mundo** (clique duas vezes: o primeiro pede confirmação) e **Sair**, com o último mundo girando ao fundo. Os mundos criados aqui abrem no Java (mesma
  pasta, mesmo `meta.properties`, mesma conta de semente com letras e o mesmo ponto de nascimento). "Salvar e sair"
  na pausa volta para o menu.
- **Sons**: os mesmos `.wav` da pasta `sounds/` (se você trocou algum no Java, ouve o seu aqui também), com as regras
  do `Sounds.java`: quebrar e colocar conforme o material, passos, respingo, pegar itens, comer, dano, a voz de cada
  criatura de tempos em tempos e ao atacar, pavio e explosão do creeper, flechas, domar o lobo e os cliques do menu.
  Volume pela distância, som do lado certo e o volume das configurações do Java.
- **Sombras do sol** (mapa de sombras do `GLRenderer.java`, com o mesmo cache: só é refeito quando o sol anda, você
  sai da região ou um pedaço perto muda). Desligam junto com a opção "sombras" das configurações do Java.
- Mundo infinito: os pedaços são gerados e montados em várias threads ao mesmo tempo.
- Céu, nuvens, neblina, água transparente com reflexo, oclusão nos cantos, luz do céu (com a luz que entra embaixo de saliências).
- Física do jogador (traduzida do `Player.java`/`Entity.java`): gravidade, pulo, colisão com cubos, lajes e escadas,
  subida sozinha de degraus de meio bloco, nadar, e voar com dois toques no Espaço (só no criativo).
- Ciclo de dia e noite: sol e lua girando, pôr do sol, estrelas, luz mais fraca de noite. Começa na hora salva do
  mundo e o dia dura 48 minutos, como no Java.
- Usa as configurações do Java (`settings.properties`): distância de visão, campo de visão, sensibilidade do mouse,
  sombra nos cantos, reflexos e vsync.
- Teclas: **WASD** anda, **Espaço** pula (dois toques: voa), **Shift** desce voando, **Ctrl** corre, **Esc** pausa,
  **E** abre o inventário, **Q** joga fora, **Esc** pausa (a aba **Controles** da pausa lista todas as teclas), **F2** tira uma foto (pasta `fotos/`), **F3** liga/desliga a sombra dos cantos,
  **F4** (segurando) passa as horas depressa.
- Quebrar e colocar blocos com as regras do Java: escadas viradas para onde você olha e invertidas na metade de
  cima, lajes em cima/embaixo e laje sobre laje virando bloco inteiro, lajes verticais, portas de dois blocos (botão
  direito abre e fecha), tochas na parede, pingentes pendurados, blocos com frente virados para você. Plantas e
  tochas sem apoio caem, e areia e cascalho despencam. Contorno no bloco mirado.
- **Interface** como a do Java: barra com os ícones (cubinhos com as texturas do mundo e os desenhos dos itens),
  quantidades e desgaste das ferramentas, nome do item ao trocar, caixa de informações no canto e a lista de controles na pausa.
- **Inventário** (**E**): no criativo, a paleta com todos os blocos e itens (rodinha rola; clicar de novo no mesmo item
  devolve; Shift+clique manda direto para a mochila; **Limpar inventário** esvazia a mochila e a barra, com um
  segundo clique para confirmar); na sobrevivência, armadura e a grade de criação 2x2 (3x3 na
  bancada, com o botão direito nela), com as receitas do Java. Clique pega/coloca/troca, botão direito pega metade ou
  coloca um, Shift+clique passa entre a barra e a mochila, **1-9** com o mouse em cima manda para a barra.
  No inventário de sobrevivência: o **boneco do personagem** olha para o mouse e mostra a armadura vestida;
  **Shift+clique** numa peça de armadura ou no escudo veste no espaço certo; o **espaço do escudo** deixa o escudo
  na mão esquerda (defende com o botão direito quando a mão está vazia ou com arma ou ferramenta).
- **Sobrevivência**: o bloco vai rachando enquanto você segura o botão (mais rápido com a ferramenta certa, e só dá
  item com a picareta certa), o que ele solta cai no chão girando e é puxado para você, as ferramentas gastam e
  quebram, colocar gasta da mão, **Q** joga fora. Vida, fome, fôlego embaixo d'água, dano de queda, lava e cacto,
  armadura que diminui o dano, comer e vestir com o botão direito. Ao morrer os itens caem onde você estava.
- **Baús e fornalhas** (botão direito abre), guardados no `meta.properties` igual ao Java: o baú do iglu vem com os
  mesmos itens que viria no Java; as fornalhas assam o tempo todo (8 s por item, com os combustíveis e o que assa
  exportados do Java) e o bloco acende enquanto assa; quebrar um baú ou uma fornalha espalha o que havia dentro;
  Shift+clique passa itens entre eles e a mochila.
- **Criaturas** (traduzidas do `Mob.java`/`Mobs.java`): os 27 bichos com os desenhos do Java (pernas, asas e caudas
  balançando), nascendo nos mesmos lugares (animais por bioma, peixes, tubarão e narval, pássaros, monstros no
  escuro), fugindo, pastando, revidando, voando e nadando. Monstros atacam (o creeper explode quebrando blocos, o
  esqueleto atira flechas), queimam no sol; bater neles usa o dano da ferramenta e eles soltam o que o Java solta.
  Lobo domesticável com osso (carne cura, mão vazia senta/levanta), tubarão caçando peixes e brigando com narval,
  ovos de criatura no criativo. Os bichos de terra dormem com o pedaço quando você vai longe e voltam depois.
- **Arco e flechas**: segurar o botão esquerdo puxa a corda (barrinha embaixo da mira), soltar dispara; quanto mais
  puxado, mais longe e mais forte. As flechas acertam criaturas, prendem nos blocos (e caem se o bloco sumir) e, na
  sobrevivência, dá para recolher passando por cima. O arco se gasta.
- **Dinamite**: acende com a pederneira (botão direito), explode em 3 s com a força do Java e acende as outras que
  estiverem perto (reação em cadeia). Enquanto o pavio queima, o bloco pisca.
- **Lavoura**: a enxada transforma grama ou terra em terra arada, as sementes viram trigo, o trigo cresce com luz (mais
  rápido perto da água), o osso serve de adubo e o trigo maduro dá trigo e sementes.
- **Cama**: o botão direito define onde você renasce e, de noite (sem monstros por perto), pula para a manhã.
- **Vida do mundo** (`World.tickGrowth`): folhas sem tronco por perto somem, mudas viram árvores, a grama se espalha
  pela terra e morre debaixo de blocos, terra arada abandonada volta a ser terra.
- **Configurações** (na pausa e no menu): VSync, volume, distância de visão, sombras, reflexos, sombra nos cantos,
  campo de visão e sensibilidade do mouse. Mudam na hora e são gravadas no mesmo `settings.properties` do Java
  (valem para as duas versões).
- **Mão em primeira pessoa** (`Hand.java`): o braço com a cor da pele e da camisa do personagem e o item na mão (bloco
  como cubinho com as texturas, ferramentas empunhadas, o resto em pé), balançando ao andar e dando o golpe ao bater,
  quebrar ou colocar; o arco vem para o meio da tela ao puxar a corda.
- **Ferramentas em 3D** (`src/tool_model.rs`): picareta, pá, machado, enxada e espada na mão (sua e dos amigos na
  LAN) são modelos de caixas — cabo de seção quadrada, cabeça maciça, lâmina que afina até o fio, guarda e pomo —
  com texturas de madeira, couro, pedra, ferro escovado e diamante desenhadas pelo próprio jogo, luz de cima e a
  sombra perto da mão. Os ícones do inventário continuam planos. A enxada tem lâmina quase reta, a uns 50° do cabo,
  que afina e só curva de leve na ponta (no ícone e no 3D), para não parecer machado.
  No boneco dos amigos (terceira pessoa) o cabo atravessa o punho e aponta para a frente, um pouco para cima, com a
  cabeça na ponta e a lâmina da enxada e do machado virada para baixo. Teste: `BONECO_TESTE="dx dz yaw"` põe um
  boneco perto da câmera segurando o item da mão.
- **Blocos em 3D** (`src/block_model.rs`): tocha (no chão e na parede, inclinada, com a brasa brilhando), escada
  de mão (dois montantes e degraus), trigo, cenoura, batata e beterraba (quatro pés por bloco, cada fase com a sua
  altura e cor; maduros mostram a espiga, a cenoura, a batata e a beterraba no chão), mudas de carvalho, bétula e
  cerejeira, flores, grama alta, cana-de-açúcar e pingente de gelo são montados com caixas de 1/16 de bloco em vez
  de figuras planas em X. As cores vêm de amostras pintadas pelo jogo no fim do atlas dos blocos. Teste:
  `--vitrine` monta uma vitrine com todos na frente da câmera (`VITRINE_CAM="dx dy dz pitch"` muda a câmera).
- **Ferramentas de ouro, esmeralda e cobre** (só na versão Rust, ids 320–334 = 320 + tipo×3 + material): picareta,
  machado, pá, espada e enxada de cada uma, feitas na bancada como as outras (lingote de ouro, esmeralda, lingote de
  cobre). Ouro: rápida (11) mas dura pouco (90 usos) e minera como pedra; cobre: 190 usos, velocidade 5, nível de
  pedra; esmeralda: 1500 usos, velocidade 9,5, minera tudo como o diamante.
- **Ferramentas de rubi, safira e ametista** (ids 335–349 = 335 + tipo×3 + material): rubi 1000 usos e velocidade
  10; safira 1400 usos e velocidade 9; ametista 650 usos, velocidade 10,5 e nível de ferro.
- **Armaduras de ouro, cobre, esmeralda, rubi, safira e ametista** (ids 350–373 = 350 + peça×6 + material), feitas
  como as outras com lingote de ouro, lingote de cobre ou a gema; aparecem com a cor do material no boneco do
  inventário e na mão.
- **Cada material com o seu desenho 3D** (`tool_model.rs`, `style`): madeira é simples (cabeça grossa amarrada com
  couro, pontas cegas); pedra e cobre são rústicos (pedaços tortos, amarrados); ferro e ouro são forjados (o ouro com
  anéis brilhantes no cabo); diamante, esmeralda, rubi, safira e ametista são lendários (crista e coroa na picareta,
  pontas e lâmina em meia-lua no machado, pá em lança, espada mais longa com abas na guarda, gemas embutidas, anéis
  de metal no cabo e uma gema no pomo).
- **Cristais de gemas** (só na versão Rust, nos mundos novos): rubi, safira e ametista não ficam mais dentro da
  pedra — nascem em grupos de cristais nas cavernas, presos no chão, no teto ou nas paredes (o modelo vira para o
  lado da pedra), com a ponta brilhando e uma luz fraca em volta. Rubi e safira entre y 8 e 56, ametista abaixo de
  36 (junto da ardósia-abismo). Quebrar o cristal com picareta de ferro ou melhor solta a gema (Rubi 317, Safira 318,
  Ametista 319) e dá experiência; a água e os blocos colocados não os tiram do lugar. 9 gemas fazem o bloco
  (bloco de rubi/safira/ametista) e o bloco volta a dar 9 gemas. Blocos 250–255 (os cristais usam os ids dos
  antigos minérios de gemas); os itens que os colocam são 434–439.
- **Tocha na mão ilumina**: segurando uma tocha (ou qualquer bloco que brilha, na mão ou no espaço do escudo), a luz
  anda junto — os blocos, a água, as criaturas e a mão em volta ficam iluminados, caindo um nível por bloco. A
  tocha na mão dos amigos da LAN ilumina também.
- **Desenho dos minérios**: em vez das pedrinhas em losango, cada tipo tem a sua forma — ferro, ouro e cobre são
  pepitas arredondadas e irregulares (com volume e brilho), o carvão são lascas escuras e angulosas, e o diamante e
  a esmeralda são grupinhos de cristais compridos com ponta, saindo da pedra.
- **Cristais empilháveis** (como os pepinos-do-mar): clicar com um cristal num cristal igual põe mais um no bloco,
  até 3 — 1 é um cristalzinho, 2 um grupinho de três, 3 um grupo de cinco maiores. A quantidade fica guardada na
  rotação do bloco (0, 1 ou 2), então vale para os mundos salvos e para o multijogador; quebrar solta uma gema por
  cristal. Nas cavernas eles já nascem com 1 a 3. Cada prisma tem corpo, ombro mais fino e ponta clara que brilha,
  com textura de facetas (colunas de tons, faixa de brilho e reflexos). Areia ou cascalho que cai em cima de um cristal se desfaz e vira item (o cristal fica). Teste: `VITRINE_CRISTAIS=1` com `--vitrine` (solta uma areia em cima de um rubi).
- **Balanceamento das ferramentas e armaduras** (`dados/itens.txt`): do mais fraco ao mais forte — madeira, ouro
  (o mais rápido de todos, mas quebra logo), pedra, cobre, ferro, ametista, rubi, safira, esmeralda e diamante. O
  diamante é o mais forte (nível 4 de picareta, dano maior, 1600 de durabilidade, velocidade 10) e o mais raro: nos
  mundos novos a raridade é carvão > ferro > cobre > ouro > ametista > rubi > esmeralda > safira > diamante (`world.rs`:
  chance do diamante 0,0002, esmeralda 0,0015, só 70% dos rubis). Os mundos clássicos geram igual ao Java.
- **Minérios em relevo**: os pedaços de minério (carvão, ferro, ouro, cobre, diamante e esmeralda, na pedra e na
  ardósia) saem da face do bloco em relevo baixo, só 1/16 de bloco, rente à rocha (o bloco de pedra continua inteiro
  por baixo). Textura do minério em cima e nos lados, e o pé dos lados mais escuro (sombra de contato). Os pixels do minério ficam marcados no PNG com alfa 254 (o
  `estilizar-texturas.py` marca sozinho); o jogo lê essa marca e monta o relevo (`mesher.rs`, `relief`).
- **Minérios na ardósia-abismo**: todo minério no meio da ardósia (mais vizinhos de ardósia do que de pedra) aparece
  com o fundo de ardósia (`textures/minerio_*_ardosia.png`, camadas extras no fim do atlas). É o mesmo bloco e solta
  o mesmo item; não precisou de id novo (os 256 já estão usados). Teste: `VITRINE_MINERIOS=1` com `--vitrine` (mostra também os cristais de gema).
- **Itens em 3D** (`src/item_model.rs`): os outros itens na mão também são modelos de caixas — graveto, lingotes,
  gemas, pedaços de carvão/sílex/cobre, maçã, cenoura, batata, beterraba, carnes, frango, peixe, pão, torta, melancia,
  sopa, grãos, trigo, couro, fio, pena, osso, pederneira, flecha, arco, ovos de criatura com pintas, armaduras
  (capacete, peitoral, calças, botas), baldes (vazio, água, lava), vara de pescar, barco, escudo (também na mão
  esquerda) e pérola do End. As cores saem do próprio ícone (as duas cores principais do desenho, sem o contorno).
- **Partículas** (`Particles.java`): pedacinhos com as cores da textura saltando do bloco batido ou quebrado,
  respingos ao acertar criaturas com flecha, sangue da mordida do tubarão, fumaça e fagulhas das explosões e a
  fumacinha do pavio da dinamite.
- **LAN com o Java** (o mesmo protocolo do `Net.java`, versão 21; funciona pelo Radmin VPN):
  - **Jogar em LAN** no menu: digite o IP de quem abriu o mundo (no Java ou no Rust). O terreno sai da semente e o
    anfitrião manda só os pedaços modificados; o seu progresso (posição, vida, inventário) fica guardado com ele.
  - **Abrir para LAN** na pausa: amigos do Java ou do Rust entram no seu mundo; a pausa mostra o IP para eles
    digitarem. O mundo continua andando com a pausa aberta, como no Java.
  - Sincroniza os blocos, os outros jogadores (o boneco com as cores do personagem, o item na mão e o nome em cima),
    criaturas, itens no chão (o anfitrião decide quem pega), flechas, explosões, baús e fornalhas (guardados pelo
    anfitrião), a hora, golpes nas criaturas, lobos e ovos de criatura.
  - **Chat**: **T** ou **Enter** abre a caixa, **Enter** envia, **Esc** cancela. As mensagens ficam no canto de baixo
    e somem depois de 10 s (as suas em amarelo). **Fotos**: **Ctrl+O** com o chat aberto escolhe uma imagem (png, jpg, gif
    ou bmp), ou arraste o arquivo para a janela; ela é reduzida e comprimida como no Java e aparece no chat de todos (Java e Rust).
  - Com o Rust de anfitrião, as criaturas enxergam os amigos como no Java: cada uma persegue, ataca ou atira no
    jogador mais perto, aparecem também em volta dos amigos e o chão em volta deles fica carregado. As flechas
    (de esqueletos e de jogadores) acertam os amigos.
- **Pausa** (**Esc**, ou quando a janela perde o foco) com "Voltar ao jogo", "Controles" (todas as teclas), "Configurações" e "Salvar e sair" (volta ao menu).
- Grava os pedaços mudados, a posição, a hora, o inventário, a vida, a fome, os baús, as fornalhas e as criaturas a cada
  30 s e ao fechar (só o que conhece no `meta.properties`; amigos da LAN e o resto ficam como o Java deixou).
- Água corrente (traduzida do `World.java`): cai, escorre para o desnível mais perto formando cachoeiras, espalha
  até 7 blocos no plano, seca quando perde a fonte e leva embora plantas e tochas no caminho.
- Luz de tochas e lava: cada pedaço calcula a sua, ela passa para os vizinhos quando eles carregam e é refeita em
  volta quando uma tocha é colocada ou tirada (ou quando um bloco tapa ou destapa a luz).

**Cuidados**: não abra o mesmo mundo no Java e no Rust ao mesmo tempo (um gravaria por cima do outro). Os itens
soltos no chão não são gravados (no Java também não).

**Ids de bloco em 2 bytes (Fase 0 da Grande Atualização)**: o jogo aceita até 1024 blocos (`block::MAX_BLOCKS`).
- Mundo: um pedaço só é gravado no **formato 3** (cada bloco em 2 bytes) se tiver algum bloco de id 256 ou mais;
  os outros continuam no formato 1/2 de antes. Quando um pedaço formato 3 é gravado, o `meta.properties` ganha
  `formato=3` e a versão Java passa a **esconder esse mundo** da lista (ela não conhece os blocos novos). Mundos sem
  blocos novos continuam abrindo nos dois.
- LAN: o pacote de bloco leva o byte de cima do id nos bits 16–23 (`net::pack_block`); ids até 255 saem iguais ao
  Java. Um amigo na versão Java não vê blocos novos.
- Texturas: o atlas reserva 6 camadas por **textura usada** (`block::tex_base`), não mais por id, para caber no
  limite de 2048 camadas mesmo com muitos blocos.

**Biomas e clima (Fase 1 da Grande Atualização, primeira parte)**: só nos mundos criados a partir dela
(`geracao=3` no `meta.properties`, `Generator::climate`); os mundos de antes geram exatamente igual (há um teste
que compara). Na LAN o anfitrião manda a geração (0, 1 ou 2) e amigos de versões velhas são recusados
(`net::FEATURES` = 3).
- **Bosque Cinzento**: árvores pálidas de tronco 2x2, chão com manchas de musgo pálido, neblina cinza forte.
- **Savana**: acácias (tronco que entorta e copa achatada, às vezes com um segundo galho), muita grama seca.
- **Pântano**: o terreno é puxado para perto do mar (`swampiness`), com poças, lama, carvalhos com cipó,
  arbustos de vaga-lumes e neblina verde leve.
- Em todo lugar: moitas de bambu (cresce até 12 blocos), flores silvestres. Blocos 256 a 271, itens 440 a 455;
  receitas de tábuas (as novas valem como tábuas comuns) e mudas que viram árvores (`world::tree_blocks`, usada
  pelo gerador e pelas mudas).
- Ambiente (`particles.rs`): folhas caindo das copas (mais nas pálidas e nas cerejeiras), vaga-lumes de noite
  perto dos arbustos e a neblina do bioma (`uMist`/`uMistCol` nos shaders), que muda devagar ao andar.
- Texturas novas em `ferramentas/estilizar-texturas.py` (`WOODS`, `NEW_SOLIDS`, `plant_sprite`).

**Fase 1, segunda parte** (também só nos mundos novos):
- **Vigia de Casca** (bicho 31) e o **Cerne** (bloco 272): em 1 de cada 4 árvores pálidas há um Cerne no tronco. De
  noite um vigia nasce perto dele (no máximo um por Cerne e 4 no mundo). Ele congela enquanto o jogador olha para ele
  (`Sight.watched`: olhar a menos de ~53°, até 48 blocos, com visão livre) e não leva dano enquanto o Cerne existe;
  bater nele mostra um rastro laranja até o Cerne. Quebrar o Cerne desfaz o vigia (8 de XP); de dia ele volta para a
  árvore.
- **Tatu** (bicho 32, savana): se enrola com o jogador a menos de 4 blocos (leva só 1/4 do dano enrolado), solta uma
  **escama** (item 457) a cada 5–15 min e come sementes. 6 escamas fazem a **armadura de lobo** (item 458), que se
  coloca no lobo domado com o botão direito e aguenta 64 de dano por ele (salva junto com o lobo).
- **Variantes de clima** (`Mob::climate`: 0 normal, 1 frio, 2 quente, pelo bioma onde nasce; os filhotes herdam):
  muda a cor do lobo, porco, vaca e galinha (`mob::climate_color`); vai pela LAN no `mob_anim`.
- **Peças de madeira**: escada, laje, laje vertical e porta das madeiras pálida, de acácia, de bambu e da cerejeira
  (blocos 273 a 400, itens 461 a 476; materiais 6 a 9 de `SHAPE_MATS`, portas de madeira 2 a 5). As lajes dessas
  madeiras só juntam com a mesma madeira. As texturas das portas novas são a da porta de bétula recolorida pela cor
  média das tábuas.
- Ovos de criação 459 (vigia) e 460 (tatu). Testes: `vigia_so_morre_sem_o_cerne_e_tatu_enrolado_aguenta`,
  `pecas_das_madeiras_novas`, `ovos_novos_e_antigos`. Vitrine das peças: `VITRINE_MADEIRAS=1 ... --vitrine`;
  zoológico só de alguns bichos: `ZOO_TIPOS="31 32r 9a 0c1" ... --zoologico` (r enrolado, a armadura, cN clima).

**Fase 2, primeira parte: cobre que oxida** (`src/copper.rs`; os blocos existem em qualquer mundo, mas só
  oxidam sozinhos nos mundos novos, para um mundo antigo não virar formato 3 sem o jogador pedir):
- 4 estágios (novo, exposto, desgastado, oxidado) para bloco de cobre (237 e 401–403), cobre cortado (404–407),
  grade (408–411, transparente), lâmpada apagada (412–415) e acesa (416–419, luz 15/12/8/4), escada, laje e laje
  vertical de cobre cortado (420–475, materiais 10 a 13 de `SHAPE_MATS`) e porta de cobre (476–547, portas 6 a 9).
  Itens 477 a 507; a cera é o item 508 (fardo de feno na fornalha).
- O `tick_growth` sorteia o bloco e `tick_copper` avança um estágio com 1/4 de chance (~20 min por estágio).
- **Encerado = bit 0x80 do byte de estado** (`Chunk.rot`), que o cobre não usa para girar: não precisa de blocos a
  mais. Abrir a porta mantém o byte; quebrar o bloco perde a cera.
- `use_copper`: machado tira a cera ou volta um estágio (gasta a ferramenta), cera encera, a lâmpada liga e desliga
  com a mão livre (ou com um item que não é bloco). Na porta, as duas metades mudam juntas.
- Texturas de `ferramentas/gerar-cobre.py` (o bloco de cobre e a porta de carvalho recoloridos, com manchas de
  verdete). Vitrine: `VITRINE_COBRE=1 ... --vitrine`. Teste `cobre_tem_os_quatro_estagios_em_todas_as_formas`.

**Fase 2, segunda parte: Golem de Cobre e baú de cobre**:
- **Baú de cobre** (bloco 548, item 509; 8 lingotes de cobre em volta de um baú): um baú comum para tudo
  (`block::is_chest`), mas é dele que o golem tira os itens.
- **Golem de Cobre** (bicho 33): nasce de uma abóbora posta em cima de um bloco de cobre (`try_copper_golem`, também
  quando um amigo da LAN coloca), no estágio e com a cera do bloco. `copper::golem_job` (só no anfitrião): a cada
  segundo procura baús até 10 blocos de lado e 3 de altura; pega até 16 itens da primeira pilha do baú de cobre que
  tenha destino (um baú comum que **já tem** o item e tem espaço), leva e guarda; sem nada a fazer fica perto do baú
  de cobre. Se o destino sumir no caminho, devolve ao baú de cobre. Desiste de um baú que não alcança em 25 s.
- Oxida sozinho (15–25 min por estágio), cada estágio mais lento; no 3 vira estátua (`update` para). Machado tira
  a cera ou volta um estágio; cera congela. Ao morrer solta 1–3 lingotes e o que carrega. Salvo no mundo com o
  campo `g estágio,encerado,item,quantidade,desgaste` (`Mob::save`); na LAN vai o estágio no `mob_anim`.
- Testes: `golem_guarda_so_onde_ja_tem_o_item_e_fica_salvo`. Para ver ele trabalhando:
  `VITRINE_GOLEM=1 ... --vitrine --foto-e-sair 900` (mostra no console o conteúdo dos baús a cada 120 quadros);
  estágios no zoológico com `ZOO_TIPOS="33 33o1 33o2 33o3"`.
- A fase 2 está completa.

**Fase 3, primeira parte: energia** (`src/energy.rs`):
- Blocos 549 a 559: minério de energia (só nos mundos novos, veios na ardósia abaixo de y 26, solta 4–5 pós), pó
  apagado/aceso, alavanca, botão, placa de pressão e tocha de energia (ligada/apagada). Itens 510 a 515. São modelos
  de caixas coloridas (`block_model`: amostras novas de energia e pedra; o pó desenha os braços pelos vizinhos em
  `energy::dust_links`); as texturas de `ferramentas/gerar-energia.py` são o minério e os ícones.
- **Sinal do pó no byte de estado** (0–15). Qualquer `set` com energia por perto põe a posição numa fila
  (`energy_touch`); `tick_energy` atende até 48 por quadro: acha os pedaços de pó ligados (até 1024), semeia 15 no
  pó encostado em fonte ligada ou em bloco carregado forte, espalha perdendo 1 por bloco e avisa os consumidores.
- Carga: fonte apoiada num bloco (e tocha embaixo) carrega **forte** (alimenta pó e consumidores); pó aceso em cima
  carrega **fraco** (só consumidores). A tocha apaga com o bloco de apoio carregado (atraso 0,1 s).
- Consumidores: lâmpada de cobre troca a cada pulso e porta abre/fecha só na mudança (bit 0x40 do estado = "estava
  com sinal"; a cera continua no 0x80); dinamite acende. Botão solta em 1 s, placa 0,5 s depois que saem de cima
  (jogador do anfitrião e criaturas). Só o anfitrião calcula.
- Teste no jogo: `VITRINE_ENERGIA=1 ... --vitrine --foto-e-sair 280` liga e desliga a alavanca e escreve no console
  o sinal de cada pó, a lâmpada, a porta e a tocha. Testes: `pecas_de_energia_na_tabela`,
  `minerio_de_energia_so_nos_mundos_novos`.

**Fase 3, segunda parte: funil e bancada automática** (`src/automation.rs`):
- **Funil**: blocos 560 (bico para baixo) e 561–564 (bico para +z, -x, -z, +x; `hopper_for` escolhe pelo lado
  clicado), item 516. **Bancada automática**: bloco 565 (gira como a fornalha; a frente é `rot & 3`), item 517.
  Os dois guardam os itens no mesmo mapa dos baús (`block::is_chest` inclui os dois; o vetor tem sempre 27, mas o
  funil usa 5 e a bancada 9, e a tela mostra 5 numa fileira ou a grade 3x3 — `containers::open_block`).
- `tick_hoppers` (anfitrião, a cada 0,4 s): para cada funil carregado (achado pelas chaves do mapa dos baús) sem
  sinal, empurra 1 item (`feed`: baú/funil; bancada só nos espaços que já têm o item, o mais vazio; fornalha: de cima
  na entrada, de lado no combustível) e puxa 1 (`draw_from`: baú/funil de cima, ou a saída da fornalha) ou recolhe
  os itens soltos logo acima (avisa a LAN com DROP_GONE).
- Bancada: `energy::react` chama `crafter_react`; na subida do sinal (bit 0x40) `crafter_pulse` monta a receita
  (`items::match_recipe` 3x3), tira 1 de cada espaço e põe o resultado no baú/funil da frente ou solta pela frente.
- O `mesher` agora usa `rot & 3` para girar blocos (os bits de cima do estado ficam livres).
- Teste no jogo: `VITRINE_AUTOMACAO=1 ... --vitrine --foto-e-sair 400` (baú com 12 tábuas → funil → bancada com o
  molde 2x2 → baú; a alavanca dá 3 pulsos e saem 3 bancadas). Teste `funil_e_bancada_automatica`.
- A fase 3 está completa.

**Fase 4, primeira parte: arqueologia** (`src/archaeology.rs`):
- Blocos 566–569 (areia antiga, estágios 0–3) e 570–573 (cascalho antigo): um bloco por estágio, para a textura
  mostrar o achado aparecendo. Não soltam nada ao quebrar. Vasos decorados 574–579 (forma de caixas, um por desenho,
  itens 528–533; 4 cacos iguais em cruz). Itens: pincel 518 (64 usos), cacos 519–524, moldes 525–527.
- Pincel (`use_brush`, chamado no `use_aimed`): o botão direito segurado repete a cada 0,2 s; 3 passadas avançam um
  estágio (`Extras.brush` guarda o bloco e as passadas); no último vira areia/cascalho e o achado (`find`) pula pela
  face mirada (`spawn_drop`, que no cliente pede ao anfitrião). O pincel na mão não coloca blocos.
- Ruínas (`world::ruin_site`/`build_ruin`, só `climate`): 6% dos pedaços, se o centro for deserto (tipo 0), praia
  (1) ou savana (2) e o 7x7 em volta for plano e fora da água. Paredes de arenito, tijolos de pedra ou tijolos, o meio
  de areia ou cascalho e 4 a 7 blocos antigos enterrados (até 2 abaixo do chão). Teste
  `ruinas_com_areia_antiga_so_nos_mundos_novos`.
- Moldes: o enfeite fica nos bits altos do desgaste (`wear >> 16` = molde * 16 + material; o desgaste de verdade é
  `wear & 0xFFFF`, usado no `use_tool`, na barra e no nome). `trim_craft` (peça + molde + material, em qualquer lugar
  da grade) entra antes das receitas no `craft_result` da tela. O boneco (`players::body`) recebe o id com os bits do
  enfeite: pintura troca a cor, faixa e detalhes desenham caixas a mais. Teste
  `molde_enfeita_a_armadura_e_guarda_o_desgaste`.
- Teste no jogo: `VITRINE_ARQUEOLOGIA=1 [VITRINE_SOBREVIVENCIA=1] ... --vitrine [--tela inventario]` (os estágios,
  os vasos, o pincel limpando uma areia antiga, com o achado no stderr, e a armadura enfeitada).
- Texturas: `python rust/ferramentas/gerar-arqueologia.py`.

**Fase 4, segunda parte: sacola e estante com nichos** (`src/bundle.rs`):
- Itens: sacola 536 (pilha 1), papel 537, livro 538; estante com nichos é o bloco 580 (item 539, girável).
- Sacola: o conteúdo fica no mapa dos baús numa posição que não existe (`x` = número da sacola, `y = -1000`,
  `z = 0`), gravado no meta.properties como `bau.N,-1000,0` (mundos antigos não mudam). O número fica no desgaste do
  item; a sacola nova ganha um número sorteado ao abrir (`use_bundle`, no botão direito com ou sem bloco mirado).
  Na LAN o amigo abre e devolve com CHEST_OPEN/CHEST_SET (o anfitrião aceita `y = -1000` e confere o limite).
  9 espaços (`containers::open_size`); limite de 64 com peso 64/pilha máxima (`put`, `room`); `bundle_click`
  substitui o clique comum nos espaços da sacola; o Shift+clique passa pelo `add_to_open`, que também limita.
- Estante: os 6 nichos são os bits 2..7 do byte de estado (0..1 = direção da frente). `use_shelf` só age na frente:
  acha o nicho pelo ponto do clique (`niche_at`, o contrário do `turn`), tira o livro ou guarda o da mão. Os livros
  são caixas (`books`, 3 lombadas por nicho, cores 44–47 das amostras) desenhadas pelo `mesher` por cima do cubo
  normal. Quebrar, explodir ou um amigo quebrar solta os livros (`spill_shelf`, no anfitrião).
- Testes: `sacola_guarda_ate_64_de_tipos_diferentes`, `estante_tem_seis_nichos`. No jogo:
  `VITRINE_SACOLA=1 ... --vitrine` (3 estantes: cheia, 3 livros, vazia; no quadro 60 abre a sacola e guarda 50
  pedregulhos, 14 das 30 tábuas e recusa o pincel; tire a foto depois do quadro 60 para ver a tela).
- Texturas: `python rust/ferramentas/gerar-sacola-estante.py`.
- A fase 4 está completa.

**Fase 5, primeira parte: Salões de Cobre, gerador de desafio e cofre** (`src/trial.rs`):
- Blocos: tufo 581, tufo polido 582, tijolos de tufo 583, tufo talhado 584 (itens 541–544, receitas 2x2 e 1x2),
  gerador de desafio 585 (esperando), 586 (ativo, luz 10) e 587 (esgotado), cofre 588 (girável, luz 5); os itens 545
  e 546 só servem no criativo. Item 540 Chave do desafio (ícone 191).
- Tufo no mundo: `stone_kind`, bolsões (`noise3` > 0,74) entre a ardósia e y 56, só `climate`.
- Estrutura (`Generator::hall`, só `climate`): 40% das regiões de 160 x 160 blocos, chão em `sea - 30`, salão
  central 15 x 15 x 7, 2 a 4 salas laterais 11 x 11 x 5 a 22 blocos do centro, corredores 3 x 4, escadaria de
  degraus de cobre cortado (encerados) saindo do fundo de uma sala até um chão seco (até 90 degraus; sem chão seco
  não há salão). Cada pedaço desenha a sua parte (`build_halls`, depois das vilas), em 3 passadas: cascas, ar e o
  que fica dentro (geradores, cofres, lâmpadas no chão em volta dos geradores, na faixa de cobre das paredes e no
  teto, colunas, vasos). O cobre vem envelhecido e encerado (bit 0x80), então não muda com o tempo.
- Gerador (`tick_trials`, só no anfitrião): a cada 0,5 s procura geradores a até 9 blocos de cada jogador da
  sobrevivência (este e os amigos da LAN); acorda com `wave_size(n)` = 4 + 2 por jogador a mais (até 12) monstros
  do tipo `spawner_mob` (pela posição), até 2–4 vivos de cada vez. Vencida a onda: uma chave por jogador que lutou
  (`who`), bloco esgotado, descanso de 1200 s gravado em `gerador.x,y,z`. Sem ninguém a 20 blocos por 30 s, a onda
  desiste. Gerador ativo ou esgotado sem estado (mundo fechado no meio) volta a esperar.
- Cofre (`use_vault`/`open_vault`): com a chave na mão; abre uma vez por nome (`cofre.x,y,z` = nomes separados
  por `;`) e joga `vault_loot` (3 a 5 sorteios) pela frente. O amigo manda VAULT_USE (38) e tira a chave; se o
  anfitrião recusar, devolve com TOAST e GIVE.
- Testes: `saloes_so_nos_mundos_novos_e_inteiros`, `gerador_e_cofre`. No jogo (semente 2024, salão em -109 58 387):
  `TESTE_SALOES=1 ./mundo-de-blocos.exe --semente 2024 --so-ler --posicao -125.5 58.3 387.5 4.712 -0.05 --voando
  --foto-e-sair 440` (sobrevivência; mostra o gerador no stderr a cada 40 quadros, derruba a onda a partir do
  quadro 200 e no 420 abre o cofre mais perto duas vezes e como "Amigo").
- Texturas: `python rust/ferramentas/gerar-saloes.py`.

**Fase 5, segunda parte: vento, veneno, armadilhas e Martelo de Queda** (`src/wind.rs`):
- Itens: 547 Rajada de vento (ícone 192), 548 Haste de vento (193), 549 Núcleo pesado (194, só no cofre, peso 0,6),
  550 Martelo de Queda (195, durabilidade 500, dano 6). A folha de ícones agora tem 8 fileiras (`ITEMS_Y` no
  `ui.rs`). Receitas: haste → 4 rajadas; núcleo em cima da haste → martelo; 7 tijolos de tufo + arco (ou rajada) +
  pó de energia → lançador de flechas 589 (item 551) ou de vento 590 (item 552), giráveis.
- Criaturas: 34 Redemoinho (30 de vida; fica a 4–9 blocos, anda de lado, pula com vy 10, mira 0,7 s e atira rajadas
  a cada 1,6–2,8 s; gravidade 14, sem dano de queda, não queima no sol; solta 1–2 hastes) e 35 Esqueleto do brejo
  (o esqueleto com musgo: mira mais devagar, +1,4 s entre tiros, flechas com `poison` = 4 s; troca o esqueleto no
  pântano perto da superfície). Os geradores sorteiam entre 6 tipos (o redemoinho conta duas vezes). Modelos em
  `bichos.txt`; as pernas 8/9/10 giram em torno de y (`spin`).
- Rajadas (`Gust`: dono ≥ 0 criatura, -1 este jogador, -2 amigo, -3 armadilha): 15 blocos/s, 4 passos por quadro,
  estouram em bloco, criatura ou jogador (raio 2,6). Empurram este jogador (vy até 6 + 13k; a própria rajada mede
  do ponto do corpo mais perto, vy até 6 + 15k, e guarda `wind_jump`: acima da altura do estouro a queda não conta)
  e, no anfitrião, as criaturas. Na LAN vão por GUST (40), que o anfitrião confere e repassa.
- Veneno (`Effects`): 1 de dano a cada 1,25 s, nunca o último coração, corações verdes; some no criativo e ao
  renascer. O amigo atingido recebe POISON (39).
- Martelo (`hammer_smash` no `hit_mob`): caindo (`fall_dist` > 1,5), +4 por bloco nos 3 primeiros, +2 nos 5
  seguintes e +1 dali em diante; zera a queda e empurra quem está a até 3,5 blocos.
- Armadilhas (`Hall::traps`): 75% dos corredores têm uma placa de pressão a 9–14 blocos do centro, encostada num
  lançador na parede (60% de flechas, 3 de dano; 40% de vento) virado para o corredor. O lançador dispara na subida
  do sinal (`trap_react`, bit WAS_ON).
- Testes: `martelo_e_vento` e as armadilhas em `saloes_so_nos_mundos_novos_e_inteiros`. No jogo:
  `TESTE_VENTO=1 ./mundo-de-blocos.exe --semente 2024 --so-ler --posicao -60.5 120 400.5 0 0 --foto-e-sair 330`
  (sobrevivência: quadro 60 rajada no chão, 130 flecha envenenada, 160 redemoinho e esqueleto do brejo, 300 golpe
  do martelo caindo de 6 blocos); `VITRINE_VENTO=1 ... --vitrine --posicao -60.5 96 400.5 0 -0.3 --voando` mostra
  os lançadores e os dois bichos.
- Texturas e ícones: `python rust/ferramentas/gerar-vento.py`.
- A fase 5 está completa.

**Fase 6, primeira parte: Abismo Silencioso, lodo-eco, sensor de eco e gritador** (`src/abyss.rs`):
- Blocos: lodo-eco 591 (item 553, pá, dureza 0,6), sensor de eco 592 (apagado, luz 1) e 593 (aceso, luz 6; item
  554), gritador 594 (item 555). Sensor e gritador são modelos de caixas (base de meia altura; o sensor tem 4
  antenas, que pegam a textura pela posição: metade de cima das faces de lado).
- No mundo (só `climate`): `Generator::abyss` (ruído 2D de 120 blocos, > 0,67, ~17% das colunas) escava salões
  baixos entre y 12 e 26 (`abyss_carve`, no fim do `column`) e `grow_abyss` (antes dos cristais) forra de lodo o
  chão (quase todo), o teto e as paredes da pedra exposta entre y 11 e 29, e põe no chão sensores (2%) e gritadores
  (0,6%, com o bit `NATURAL` no byte de estado).
- Sons (`vibrate`): passos (não agachado; `footsteps` agora diz se deu um passo), aterrissar depois de 0,35 s no
  ar (`abyss_steps`), quebrar e pôr blocos, flechas batendo (`thuds` no `update_arrows`), rajadas e explosões. O
  amigo da LAN manda os dele ao anfitrião (VIBE, 41; o anfitrião confere se está a até 12 blocos do amigo); o
  resto só o anfitrião ouve. `tick_abyss` (anfitrião) acende os sensores a até 8 blocos por 1,5 s (+0,5 s de
  descanso); o sensor aceso é fonte de energia (`energy::source_on`).
- Gritador (`shriek`): quando um sensor a até 8 blocos dele ouve um jogador (não do criativo), grita (5 s entre
  gritos; som e partículas a todos por ABYSS 42, tipo 0). Se for `NATURAL`, conta um aviso para o nome do jogador
  (até 3; 10 s de calma; cai 1 a cada 10 min) e escurece a tela dele por 8 s (ABYSS tipo 1 para o amigo). A
  escuridão é a neblina com força acima de 1 (`uMist` 1 a 2 encurta o fim da neblina até 6 blocos).
- Lodo que se espalha (`sculk_feed`, no `damage_mob` quando a criatura morre): lodo a até 5 blocos bebe a
  experiência e cobre 3 + 2 x experiência blocos de pedra exposta ligados ao lodo (5% com um sensor em cima); sem
  pedra para cobrir, a experiência fica com o jogador.
- Testes: `abismo_so_nos_mundos_novos`, `lodo_cobre_so_pedra`. No jogo (semente 2024, gritador em -272 17 -26):
  `TESTE_ABISMO=1 ./mundo-de-blocos.exe --semente 2024 --so-ler --posicao -272.5 20 -22.5 3.14 -0.25
  --foto-e-sair 230` (sobrevivência: quadro 60 um passo acende os sensores, o pó e a lâmpada de cobre e dá o
  aviso 1; quadro 140 outro passo sem aviso; quadro 200 um zumbi morre ali). `VITRINE_ABISMO=1 [VITRINE_ESCURO=1]
  ... --vitrine` mostra os blocos (e a escuridão do aviso) e, no quadro 90, o lodo se espalhando na ardósia.
- Texturas e sons (`eco_sensor`, `grito`): `python rust/ferramentas/gerar-abismo.py`.

**Mundos novos do menu**: até a fase 6 o menu criava os mundos com `geracao=2`, então os mundos criados pelo menu
não tinham nada da geração da Grande Atualização (biomas da fase 1, ruínas, Salões de Cobre, Abismo); só os de
`--semente` tinham. Agora `menu::create_world` grava `geracao=3`. Os mundos já criados continuam como estão (mudar
a geração no meio criaria emendas entre os pedaços já gerados e os novos).

**Fase 6, segunda parte: Cidade Esquecida e Guardião Cego** (`src/city.rs`, `src/guardian.rs`):
- Blocos: tijolos de ardósia 595 (item 556), ladrilhos de ardósia 596 (557), basalto 597 (558).
- Cidade (`Generator::city`, só `climate`): uma região de 256 x 256 pode ter uma (55%), no ponto (de 6 sorteados)
  com o Abismo mais forte (> 0,62); ~40% das regiões têm. Praça "quadrada arredondada" de 45 blocos, ar de y 13
  até 13 blocos de altura no meio (7 na borda), chão em y 12 (ardósia, lodo e tijolos; avenidas de ladrilhos em
  cruz), lodo nas paredes em volta, portal de basalto no meio (pilares de 8, viga com falhas), 8 colunas de
  basalto, até 12 casas 7 x 7 em ruína (paredes que se desfazem para cima, porta para a avenida) e um baú no fundo
  de quase todas (`City::chests`). 4 gritadores `NATURAL` nas avenidas (a 10 blocos do meio) com sensores ao lado.
  `build_cities` roda depois do `grow_abyss`. O baú da cidade (`Generator::city_chest`) enche na primeira vez que
  abre (`fill_city_loot`, sempre o mesmo para o mesmo baú: diamante, esmeralda, ferro, ouro, gemas, livro,
  flechas, lodo-eco, sensores, moldes, rajadas).
- Guardião Cego (`mob::GUARDIAN`, 36; 200 de vida, 0,5 x 2,9): o aviso depois do 3º (`abyss::SUMMON`) chama o
  Guardião perto do gritador (`summon_guardian`; só um a até 48 blocos). Sai do chão em 5 s (`emerge`, parado e
  sem apanhar), ouve a até 16 blocos (`guardians_hear`, chamado no `hear`: os mesmos sons dos sensores) e vai até o
  último som (`listen`); fareja a cada 5 a 8 s quem está a até 6 blocos e sente quem encosta. Golpe de perto: 14
  (a armadura ajuda). Estrondo (`boom`, 1,7 s carregando; `sonic_boom`): 10 de dano sem armadura nem escudo, a
  até 15 blocos, através das paredes, quando o som veio de alguém a mais de 5 blocos ou que ele não alcança (preso
  1,5 s, ou no alto bem ao lado). Não é empurrado; o golpe mostra a ele de onde veio. 60 s sem ouvir nada: cava
  de volta (3,5 s) e some sem soltar nada. Morto: 50 de experiência (o lodo não bebe), 2 a 4 diamantes e 1 a 2
  sensores. LAN: o anfitrião decide; ABYSS tipo 2 (saindo do chão) e 3 (estrondo, de/para) levam o som e as
  partículas aos amigos, e o MOBS leva quanto está enterrado e se está carregando (`mob_anim`).
- Testes: `cidade_so_nos_mundos_novos_com_baus`. No jogo (semente 2024, cidade em -1479 13 -1208):
  `TESTE_GUARDIAO=1 [BAU=-1463,13,-1192] ./mundo-de-blocos.exe --criar cidade 2024 --posicao -1472.5 13 -1208.5
  1.57 0 --foto-e-sair 1250` (quadro 60: aviso com 3 já dados chama o Guardião; 175: o jogador vai para o alto de
  um pilar a 11 blocos e faz barulho; 700: golpe no Guardião; 900: ele cava de volta). `FOTO_GUARDIAO=1` põe o
  Guardião parado à frente e tochas em volta para a foto.
- Texturas e sons (`guardiao`, `guardiao_sai`, `estrondo_carga`, `estrondo`): `python rust/ferramentas/gerar-cidade.py`.

**Fase 7, primeira parte: baleia-nuvem, a montaria voadora** (`src/whale.rs`):
- Bloco 598 filhote seco de baleia-nuvem (item 560; modelo de caixas, o estado 0/1 é o quanto já se molhou); item
  559 arreio (3 couros em cima, lã, nada, lã embaixo). Criatura `mob::WHALE` (37; 40 de vida, 1,1 x 2,0), modelo
  37 e `WHALE_HARNESS` (com as tiras e o banco); as nadadeiras (perna 5/6) remam com `spin`.
- No mundo (só `climate`): `dry_calves` (depois do `decorate`) põe o filhote seco em cima da areia do deserto
  (hash < 0,0004 por coluna). O sorteio de blocos (`calf_tick`) com água encostada em algum lado molha (estado 1)
  e, na vez seguinte, choca (`hatch`): filhote de baleia (`GROW_TIME`, 10 min; balde de água nele: -2 min).
- A baleia (`Mob::whale`): sozinha, passeia devagar a 5 blocos do chão (o filhote a 2,5), sem gravidade nem dano
  de queda; fica no mundo (`persistent`; o arreio vai salvo como ";w1" depois dos 3 campos do filhote).
- Montar (`use_on_whale`): arreio na adulta veste; com arreio, botão direito sobe (`ex.mount` = id da baleia);
  Shift + mão vazia tira o arreio. Montado, `steer_whale` (antes da física, no lugar dela) transforma as teclas
  em `Mob::steer` (velocidade 7 para os lados, 4 para cima/baixo, a direção do olhar) e `carry_riders` (depois
  das criaturas) põe o jogador no lugar do piloto (`seat_pos`, 4 lugares em `SEATS`). Shift desce; no ar abre o
  paraquedas (`ex.chute`: a queda fica em 2,5 blocos/s e não conta para o dano), que também abre ao carregar um
  mundo salvo.
- LAN: a baleia e o arreio vão no MOBS (`whale::anim`).

**Fase 7, segunda parte: a baleia com 4 lugares na LAN** (`src/whale.rs`):
- `Mob::seated`: o número do jogador em cada lugar (0 = anfitrião ou sozinho, -1 = vazio), em losango (`SEATS`:
  piloto na frente, dois lado a lado atrás, um no fundo). `sit` ocupa o primeiro vago; `stand` tira e anda os de
  trás para a frente (o primeiro vira piloto, com aviso). Quem decide é o anfitrião (`whale_action`, que serve ao
  botão direito dele e ao dos amigos) e ele manda a lista a todos (`RIDE` 0, na hora e a cada 1 s); cada um se acha
  nela (`check_seat`) e sobe, troca de lugar ou desce.
- Mensagem `RIDE` (43): 0 lugares; 1 botão direito do amigo (baleia, item, agachado; o item sai no amigo na hora);
  2 desceu; 3 rumo do amigo piloto (20 vezes por segundo; `drive_whales` usa o último, e sem notícia há 0,5 s a
  baleia para no ar). Quem sai do mundo perde o lugar.
- Suave na tela do amigo: o MOBS leva o relógio do anfitrião no fim; a baleia guarda as últimas posições
  (`net_hist`) e fica onde estava 0,15 s atrás (`glide`, entre as duas posições em volta; atrasado, segue o rumo
  por até 0,2 s). Os jogadores sentados aparecem no lugar deles da baleia (no `net_update`), sem atraso próprio.
- Paraquedas visível: o STATE leva `ex.chute` no fim; `players::draw_chute` desenha a cúpula de 8 gomos e as cordas
  (nos amigos e em você, olhando para cima).
- Testes: `quatro_lugares_e_o_de_tras_vira_piloto`. Na LAN (duas janelas): `TESTE_BALEIA_LAN=anfitriao
  ./mundo-de-blocos.exe --mundo lanbaleia --abrir-lan --foto-e-sair 1000` e, 6 s depois,
  `TESTE_BALEIA_LAN=amigo ./mundo-de-blocos.exe --entrar 127.0.0.1 Amigo --foto-e-sair 900` (o anfitrião sobe e voa,
  o amigo senta atrás, vira piloto quando o anfitrião desce, voa e desce de paraquedas; os dois escrevem a
  velocidade da baleia a cada 30 quadros). Fotos: `FOTO_LAN=frente`, `lado`, `tras` ou `paraquedas`.
- Testes: `filhote_seco_no_deserto_e_arreio_salvo`. No jogo: `TESTE_BALEIA=1 ./mundo-de-blocos.exe --criar
  baleia 2024 --foto-e-sair 700` (choca, balde, arreio, sobe com Espaço, voa com W, desce com Shift no ar);
  vitrine: `VITRINE_BALEIA=1 VITRINE_CAM="0 1 -5 0.05" ./mundo-de-blocos.exe --semente 2024 --so-ler --vitrine`.
- Texturas e som (`baleia`): `python rust/ferramentas/gerar-baleia.py`.

## Próximos passos (na ordem sugerida)

1. (nada pendente da LAN; sugestões são bem-vindas)

## Ferramentas

- `ferramentas/estilizar-texturas.py` (Python com numpy e Pillow): **o estilo atual** das texturas dos blocos, em
  64 px por face, "desenhado": formas limpas (pedras com contorno, tábuas com emendas, veios da casca, folhas), poucos
  tons com luz e sombra em degraus e quase nenhum chuvisco. As cores vêm de `textures/originais-16px`; os blocos com
  desenho (baú, porta, fornalha, plantas...) são ampliados com bordas suaves. Rode
  `python rust/ferramentas/estilizar-texturas.py` (ou com os nomes de algumas texturas) na pasta do jogo.
- Inventário criativo em abas (`items::creative_tabs`, `screens.rs` `tab_rects`/`set_palette_tab`): Natureza,
  Construção, Plantas, Utilidades, Energia e máquinas, Ferramentas e armas, Armaduras, Comida, Ovos de criaturas e
  Materiais. Blocos: listas `NATURAL`, `USEFUL`, `POWER` em `items.rs`; o resto com forma de planta vai para Plantas
  e o resto para Construção. Itens: pelo tipo (ovo, armadura, ferramenta/`GEAR`, comida). Teste
  `criativo_tem_abas_com_tudo` (cada item em uma só aba); foto: `--tela abaN`.
- Ovos de todas as criaturas: 265–295 (antigas), 459–460 (vigia e tatu) e 599–603 (golem de cobre, redemoinho,
  esqueleto do brejo, Guardião Cego e baleia-nuvem); `mobs::egg_type`. Ícones no `gerar-baleia.py` (`egg`).
- Desempenho (o que mais pesa é a quantidade de faces que vai para a placa):
  - Malha de longe (`mesher::Region::far`): pedaços a mais de `FAR_FROM` (6) pedaços do jogador não fazem as faces
    que dão para o escuro total (paredes de cavernas fechadas); até `NEAR_UPTO` (4) a malha é completa. Com
    distância 256 caiu de 13,7 para 4,7 milhões de faces.
  - Só os pedaços dentro do cone da câmera são desenhados (`frustum_planes`/`box_in_frustum`), de perto para longe.
  - Sombra: só desenha os pedaços que caem no mapa (`Shadow::covers`), é refeita a cada ~2 blocos andados e no
    máximo 4 vezes por segundo, e não é refeita quando um pedaço só trocou entre a malha de perto e a de longe.
  - Medir: `PERFIL=1 mundo-de-blocos.exe ...` mostra no terminal, a cada segundo, os milissegundos de cada parte do
    quadro (`perf.rs`).
- `ferramentas/estilo_desenhado.py`: as mesmas funções do estilo desenhado (`stone`, `bricks`, `cells_stone`,
  `slab`, `tiles`, `columns`, `cracked`, `sculk`...) para os `gerar-*.py` da Grande Atualização. Tufo, ardósia,
  basalto, lodo-eco, sensor, gritador, filhote seco, areia e cascalho antigos e os lançadores já saem nesse estilo
  (nada de ruído em quadradinhos de 4 px). Rode `gerar-saloes.py` antes do `gerar-vento.py` (os lançadores usam os
  tijolos de tufo). O `gerar-baleia.py` também faz o ícone do arreio e os ovos do tatu e do vigia de casca na forma
  dos ovos antigos.
- Modelos 3D: itens novos em `item_model.rs` (bloco `// Grande Atualização`), plantas novas em `block_model.rs`.
  Bloco na mão e no chão usa `hand::block_item_faces`, que segue as caixas do bloco (vaso, funil, sensor... com a
  forma de verdade). Testes de foto: `VITRINE_ITENS="id,id,..."` (fileiras de 8 itens na frente da câmera; avisa
  "sem modelo 3D" no terminal) e `VITRINE_PLANTAS=1 ... --vitrine` (plantas novas, bambu e cipó).
- `ferramentas/gerar-texturas.py`: o estilo anterior, realista (não rode por cima sem querer voltar a ele).
- `ferramentas/gerar-icones.py`: refaz os ícones dos itens em 32 x 32 (volume, luz, veio na madeira, brilho no
  metal, facetas nas gemas), a partir dos desenhos de 16 px guardados em `textures/itens/originais-16px`.
- `ferramentas/desenhar-ferramentas.py`: desenha as ferramentas (picareta, pá, machado, espada e enxada de cada
  material) em 32 x 32, no estilo da pá e da picareta de diamante.
- `exportar-blocos.bat`: depois de criar ou mudar blocos, itens ou receitas no Java, atualiza os arquivos de `dados/`.
- `comparar-geracao.bat`: gera pedaços com o Java e com o Rust e confere se saíram iguais (rode depois de
  mexer na geração do mundo em qualquer um dos dois).
- Linha de comando: sem nada abre o menu; `mundo-de-blocos.exe [--mundo worlds\nome] [--semente N] [--posicao x y z yaw pitch] [--voando] [--hora 0..1] [--so-ler] [--abrir-lan] [--entrar IP [nome]] [--dizer quadro texto] [--foto-chat quadro arquivo] [--amigo-teste] [--excluir-teste quadro] [--limpar-teste quadro] [--vestir-teste quadro] [--zoologico] [--vitrine] [--sem-vsync]`
  (`--so-ler`: abre sem gravar nada)
  (`--hora`: 0 = nascer do sol, 0,25 = meio-dia, 0,5 = pôr do sol, 0,75 = meia-noite).
