# Sea Keeper: Português do Brasil (Brazilian Portuguese)

language-name = Português

## Main menu

menu-title = SEA KEEPER
menu-intro = O mar está vazio e o Olimpo está rindo. Vamos resolver as duas coisas.
menu-controls =
    Arrastar com botão direito: girar  |  roda: zoom  |  { $pan }: mover  |  { $updown }: subir/descer  |  { $turn }: virar
    { $powers } poderes  |  Esc cancelar  |  { $pause } pausar  |  { $speed } velocidade  |  { $overlay } camadas
    { $slice } corte de profundidade  |  { $saveload } salvar/carregar  |  { $mute } mudo
menu-continue = Continuar

## Starting branches

start-vents = Fontes termais
start-seeps = Exsudações frias
start-open = Mar aberto
start-kelp = Floresta de kelp
start-reef = Recife de coral

## Map size (new-game menu)

map-size = Tamanho do mapa
map-size-classic = Clássico
map-size-medium = Médio
map-size-large = Grande
map-size-huge = Enorme
map-specs = Recomendado: processador de { $cores } núcleos, { $ram } GB de memória, { $gpu }.
map-gpu-integrated = gráficos integrados
map-gpu-dedicated = gráficos nível GTX 1060, RX 580 ou Apple M1
map-specs-note = São estimativas. Mapas maiores pedem principalmente um processador mais rápido.

## Codex tabs

tab-vents = Fontes
tab-seeps = Exsudações
tab-open = Mar aberto
tab-kelp = Kelp
tab-reef = Recife

## Branch names inside sentences

branch-vents = fontes termais
branch-seeps = exsudações frias
branch-open = mar aberto
branch-kelp = floresta de kelp
branch-reef = recife de coral

## HUD

hud-codex = Códice
speed-mult = { $mult }x
## Seasons

season-spring = Primavera
season-summer = Verão
season-autumn = Outono
season-winter = Inverno

## Depth bands

band-sunlit = Zona iluminada
band-twilight = Zona crepuscular
band-midnight = Zona da meia-noite
band-abyss = Abismo
band-seafloor = Fundo do mar
view-surface = superfície
view-twilight = zona crepuscular
view-midnight = zona da meia-noite
view-abyss = abismo

## Overlays

## Powers

power-earth-shake = Terremoto
power-stir-currents = Agitar correntes
power-seed-waters = Semear as águas
power-raise-seabed = Erguer o leito
power-help-earth-shake = Terremoto: ergue o fundo do mar e abre uma fonte hidrotermal, ou fecha uma se você mirar nela. As fontes alimentam vida quimiossintética por décadas e depois se apagam. Fontes reais se agrupam ao longo das dorsais meso-oceânicas, então tente perto da dorsal. Sacuda um monte claro na encosta oeste para despertar uma exsudação fria: metano lento que nunca acaba.
power-help-stir-currents = Agitar correntes: reforça a ressurgência numa área de 5x5 por duas estações. A água profunda, fria e rica sobe até a luz, e o plâncton vem atrás. Na costa rasa, ela alimenta o kelp.
power-help-seed-waters = Semear as águas: espalha ferro e sílica, como cinza vulcânica ou poeira do deserto, numa área de 3x3. As diatomáceas precisam dos dois, e o ferro é o ingrediente que falta em boa parte do oceano real.
power-help-raise-seabed = Erguer o leito: levanta o fundo do mar até a metade da profundidade (os vizinhos, um quarto). É caro, mas cria novos baixios onde kelp, corais e lontras podem se instalar. Bancos rasos estão entre os pesqueiros mais ricos da Terra.

## Why a power failed

err-not-enough-glory = Glória insuficiente ({ $have } de { $need })
err-cooldown =
    { $ticks ->
        [one] Ainda recarregando (falta { $ticks } semana)
       *[other] Ainda recarregando (faltam { $ticks } semanas)
    }
err-out-of-bounds = Essa coluna está fora do mapa
err-no-sunlit-water = Só dá para semear onde há água iluminada pelo sol
err-already-shallow = Aqui o leito já está tão alto quanto Poseidon consegue erguê-lo

## Olympus's challenges

goals-all-done = Todos os desafios concluídos. O Olimpo ficou sem ideias e, para ser sincero, está com um pouco de inveja.
goal-line = * { $title } (+{ $reward }): { $text }

## Codex and species page

state-locked = bloqueada
state-eligible = pode chegar
state-establishing = se estabelecendo
state-established = estabelecida
state-cooldown = foi embora, pode voltar
info-nobody-yet = ninguém ainda
info-lives-in = Vive em: { $bands }, de { $low } a { $high } °C
info-on-vent = , sobre uma fonte
info-near-vent =
    { $zones ->
        [one] , a até { $zones } zona de uma fonte
       *[other] , a até { $zones } zonas de uma fonte
    }
list-sep = ,{" "}
food-symbiont = sulfeto, por meio de bactérias que vivem dentro dela
energy-light = Luz
energy-sulfide = Sulfeto
energy-methane = Metano

## Zone inspector

zone-empty = vazia
## Saves

save-done = Salvo. Até deuses gostam de um checkpoint.
save-failed = Não foi possível salvar: { $error }
load-done = Carregado. O mar se lembra.
load-failed = Não foi possível carregar: { $error }
load-failed-mods = Não foi possível carregar: { $error }. Este mundo foi criado com estes mods: { $wanted }. Carregados agora: { $loaded }. Ligue os mesmos mods em Configurações, Mods, e reinicie.
load-none = Ainda não há salvamento rápido. Aperte { $key } para salvar.
welcome-back = Bem-vindo de volta, Senhor. O mar seguiu em frente sem você, mais ou menos.

## Triton's feed

opening-vents = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Pelo menos a fonte na dorsal está quente, e as bactérias já se mudaram para lá.
opening-seeps = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Lá embaixo, na encosta, gás natural está vazando da lama, e os micróbios estão comendo. Devagar, constante, e com cheiro de ovo podre. Lar, doce lar!
opening-open = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Um pouco de sol, algumas diatomáceas. Já é um começo.
opening-kelp = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Mas a costa é fria e rochosa, e o kelp se firmou. Cuidado com os ouriços.
opening-reef = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Lá no sul a água é quente e clara, e os corais se instalaram. Fique de olho nas ondas de calor e nas estrelas-do-mar com ambições.
flavor-spring = Perséfone voltou. Espere uma floração de plâncton.
flavor-summer = Verão. Hélio está com força total e a água da superfície fica parada.
flavor-autumn = Perséfone desce de novo. A água começa a se misturar outra vez.
flavor-winter = Inverno. Deméter está emburrada, e as tempestades agitam as profundezas.
feed-arrived = Tritão sopra a concha: { $species } à vista! Mantenha-os alimentados até se estabelecerem.
feed-spread = Levados pelas correntes profundas, { $species } encontraram um novo lar.
feed-established = { $species } se sentiu em casa. O Olimpo está levemente impressionado.
feed-failed = { $species } desistiu e foi embora. Faltou alguma coisa: comida, calor ou espaço.
feed-collapsed = { $species } está despencando. Zeus está rindo tanto que deixou cair um raio.
feed-recolonizing = Perdemos até o último exemplar de { $species }. Pode ser que voltem se a comida voltar.
feed-vent-opened = A terra treme, e uma nova fonte começa a arrotar sulfeto. Que beleza.
feed-seep-woken = A encosta estremece e a lama racha. O gás natural começa a vazar, devagar, como vai fazer por milhares de anos. Paciência, Senhor.
feed-vent-sealed = Você fechou uma fonte. Os moradores não estão nada contentes.
feed-vent-waning = Senhor, uma fonte está ofegante. Vamos sacudir uma nova aqui perto?
feed-vent-died = Uma fonte esfriou. Seus vermes tubícolas não vão durar muito.
feed-storm = Seu irmão está jogando raios no nosso plâncton de novo. (Uma tempestade agita a água.)
feed-heatwave = Hélio está se exibindo. Uma onda de calor marinha neste verão; as anchovetas estão suando.
feed-stir = As correntes se agitam. Nutrientes profundos sobem em direção à luz.
feed-seed = Chove ferro e sílica. As diatomáceas mandam agradecimentos.
feed-raise = O leito do mar se ergue. Em algum lugar, um linguado confuso de repente está tomando sol.

## Species

species-sulfur_bacteria = Bactérias oxidantes de enxofre
species-sulfur_bacteria-fact = Bactérias como Beggiatoa formam tapetes brancos nas rochas das fontes e tiram energia do sulfeto de hidrogênio em vez da luz do sol.
species-vent_archaea = Arqueias termófilas
species-vent_archaea-fact = Alguns micróbios das fontes prosperam acima de 100 °C. Um deles, Methanopyrus kandleri, cresceu a 122 °C em laboratório.
species-giant_tubeworm = Verme tubícola gigante
species-giant_tubeworm-fact = Riftia pachyptila não tem boca nem intestino. Bactérias que vivem dentro do seu corpo transformam os químicos da fonte em comida para ele.
species-vent_mussel = Mexilhão de fonte
species-vent_mussel-fact = Mexilhões Bathymodiolus guardam nas brânquias bactérias que os alimentam, e ainda conseguem filtrar comida da água.
species-vent_shrimp = Camarão de fonte
species-vent_shrimp-fact = Camarões Rimicaris formam enxames nas chaminés. Quase cegos quando adultos, eles sentem o fraco brilho infravermelho das fontes quentes.
species-pompeii_worm = Verme-de-pompeia
species-pompeii_worm-fact = Alvinella pompejana vive em tubos nas paredes de chaminés escaldantes e é um dos animais mais resistentes ao calor que se conhece. Um velo de bactérias cobre suas costas.
species-vent_limpet = Lapa de fonte
species-vent_limpet-fact = Lapas de fonte raspam películas de bactérias das rochas e podem atapetar as superfícies ao redor de uma fonte.
species-yeti_crab = Caranguejo-iéti
species-yeti_crab-fact = Caranguejos-iéti Kiwa cultivam bactérias nos braços peludos e os balançam na água da fonte para cultivar a própria comida.
species-vent_crab = Caranguejo de fonte
species-vent_crab-fact = Caranguejos Bythograea são os predadores de topo em muitas fontes do Pacífico e arrancam os penachos vermelhos dos vermes tubícolas.
species-vent_eelpout = Zoarcídeo de fonte
species-vent_eelpout-fact = O zoarcídeo de fonte Thermarces cerberus leva o nome de Cérbero, o cão de três cabeças que guarda o submundo de Hades.
species-vent_octopus = Polvo de fonte
species-vent_octopus-fact = Vulcanoctopus hydrothermalis é um polvo pequeno, pálido e quase cego que caça nos campos de fontes da Dorsal do Pacífico Oriental.
species-squat_lobster = Lagosta-anã
species-squat_lobster-fact = Lagostas-anãs Munidopsis vasculham em volta das fontes e por todo o fundo do mar profundo, comendo o que cair lá de cima.
species-methane_archaea = Arqueias comedoras de metano
species-methane_archaea-fact = Arqueias ANME se juntam a bactérias redutoras de sulfato em pequenos aglomerados que transformam metano em sulfeto. Na lama do fundo, elas comem a maior parte do metano antes que ele escape.
species-seep_tubeworm = Verme tubícola de exsudação
species-seep_tubeworm-fact = Vermes Lamellibrachia das exsudações do Golfo do México crescem tão devagar que os maiores devem ter mais de 250 anos. Raízes enterradas puxam sulfeto da lama.
species-seep_mussel = Mexilhão de exsudação
species-seep_mussel-fact = Mexilhões Bathymodiolus childressi guardam nas brânquias bactérias que comem metano. Na prática, eles funcionam a gás natural.
species-seep_clam = Amêijoa-branca-gigante
species-seep_clam-fact = Amêijoas vesicomiídeas enfiam o pé na lama para absorver sulfeto para as bactérias das brânquias. Ao contrário da maioria das amêijoas, seu sangue é vermelho por causa da hemoglobina.
species-ice_worm = Verme-do-gelo
species-ice_worm-fact = Os vermes-do-gelo foram descobertos em 1997 escavando montes de gelo de metano no fundo do Golfo do México, onde pastam micróbios.
species-hagfish = Peixe-bruxa
species-hagfish-fact = Agarre um peixe-bruxa e ele solta um muco que incha até cerca de 10.000 vezes seu volume em menos de meio segundo. Depois ele dá um nó em si mesmo para se limpar.
species-seep_sea_star = Estrela-do-mar de exsudação
species-seep_sea_star-fact = Estrelas-do-mar comem mexilhões abrindo uma frestinha na concha, enfiando o próprio estômago lá dentro e digerindo o mexilhão na concha.
species-diatoms = Diatomáceas
species-diatoms-fact = Diatomáceas constroem carapaças de vidro com sílica e, juntas, produzem cerca de um quinto do oxigênio gerado na Terra a cada ano.
species-coccolithophores = Cocolitóforos
species-coccolithophores-fact = Cocolitóforos se blindam com placas de calcário. As Falésias Brancas de Dover são feitas em grande parte de seus restos antigos.
species-dinoflagellates = Dinoflagelados
species-dinoflagellates-fact = Alguns dinoflagelados brilham em azul quando perturbados, e é isso que faz as ondas cintilarem à noite.
species-prochlorococcus = Prochlorococcus
species-prochlorococcus-fact = Prochlorococcus é o menor e mais abundante organismo fotossintético da Terra, com cerca de 3 octilhões de células.
species-copepods = Copépodes
species-copepods-fact = Copépodes, crustáceos minúsculos do tamanho de um grão de arroz, talvez sejam os animais mais numerosos da Terra.
species-krill = Krill
species-krill-fact = O krill antártico talvez seja a espécie de animal selvagem com o maior peso total: centenas de milhões de toneladas.
species-salps = Salpas
species-salps-fact = Salpas brotam longas cadeias de clones, então um enxame pode explodir por enormes extensões do oceano em semanas.
species-anchovy = Anchoveta
species-anchovy-fact = A anchoveta peruana sustenta uma das maiores pescarias de uma única espécie do planeta.
species-sardine = Sardinha
species-sardine-fact = Todo inverno, bilhões de sardinhas sobem a costa leste da África do Sul na Sardine Run, perseguidas por golfinhos, tubarões e aves marinhas.
species-lanternfish = Peixe-lanterna
species-lanternfish-fact = Os peixes-lanterna fazem a maior migração diária da Terra, subindo centenas de metros para comer à noite e afundando de dia.
species-moon_jelly = Água-viva-da-lua
species-moon_jelly-fact = A água-viva-da-lua não tem cérebro, coração nem sangue, e mesmo assim prospera em mares onde os peixes foram sobrepescados.
species-humboldt_squid = Lula-de-humboldt
species-humboldt_squid-fact = A lula-de-humboldt pisca a pele em vermelho e branco em padrões rápidos, por isso os pescadores mexicanos a chamam de diablos rojos, diabos vermelhos.
species-bluefin_tuna = Atum-rabilho
species-bluefin_tuna-fact = O atum-rabilho mantém os músculos de natação mais quentes que a água ao redor, um truque raro entre os peixes que permite caçar em mares frios.
species-leatherback = Tartaruga-de-couro
species-leatherback-fact = A tartaruga-de-couro vive quase só de águas-vivas e consegue mergulhar mais de 1.000 metros para encontrá-las.
species-grenadier = Peixe-granadeiro
species-grenadier-fact = Os granadeiros, também chamados de rabos-de-rato, estão entre os peixes mais abundantes do fundo do mar profundo e encontram comida em parte pelo olfato.
species-giant_kelp = Kelp-gigante
species-giant_kelp-fact = O kelp-gigante pode crescer cerca de 60 centímetros num único dia, uma das taxas de crescimento mais rápidas de qualquer ser vivo.
species-sea_lettuce = Alface-do-mar
species-sea_lettuce-fact = A alface-do-mar é uma alga verde fina como papel de seda: suas lâminas têm apenas duas células de espessura.
species-purple_urchin = Ouriço-roxo
species-purple_urchin-fact = Sem predadores por perto, ouriços-roxos podem roer uma floresta de kelp até a rocha nua, um deserto de ouriços que pode durar décadas.
species-red_abalone = Abalone-vermelho
species-red_abalone-fact = Os abalones forram as conchas com madrepérola, feita de ladrilhos microscópicos de calcário empilhados como tijolos e argamassa.
species-sea_otter = Lontra-marinha
species-sea_otter-fact = As lontras-marinhas têm o pelo mais denso de todos os animais, até cerca de um milhão de pelos por polegada quadrada, porque não têm gordura.
species-sheephead = Peixe-carneiro-da-califórnia
species-sheephead-fact = Todos os peixes-carneiro-da-califórnia nascem fêmeas. As maiores fêmeas depois viram machos, com direito a cores novas.
species-harbor_seal = Foca-comum
species-harbor_seal-fact = Quando a foca-comum mergulha, seus batimentos podem cair para cerca de um décimo do ritmo em repouso para economizar oxigênio.
species-reef_coral = Coral construtor de recifes
species-reef_coral-fact = Corais de recife são animais que cultivam algas dentro das próprias células. Em água só um ou dois graus quente demais, eles expulsam as algas e ficam brancos: isso é o branqueamento de corais.
species-turf_algae = Algas de tapete
species-turf_algae-fact = Algas de tapete são gramados de algas baixas e de crescimento rápido. Se nada as pastar, elas sufocam os corais jovens.
species-parrotfish = Peixe-papagaio
species-parrotfish-fact = O peixe-papagaio raspa as algas do coral com dentes em forma de bico e mói a rocha junto. Um grande pode expelir centenas de quilos de areia branca e fina por ano.
species-crown_of_thorns = Estrela-coroa-de-espinhos
species-crown_of_thorns-fact = A estrela-coroa-de-espinhos come coral pondo o estômago para fora pela boca e digerindo o tecido vivo ali mesmo.
species-sea_cucumber = Pepino-do-mar
species-sea_cucumber-fact = Alguns pepinos-do-mar se defendem esguichando fios grudentos, ou até as próprias tripas, e depois os fazem crescer de novo.
species-reef_sponge = Esponja-de-recife
species-reef_sponge-fact = Esponjas são animais sem músculos, nervos ou órgãos. Elas bombeiam água do mar por poros minúsculos, filtram bactérias e farelos, e muitas enchem o corpo de substâncias de gosto horrível, então quase nada as come.
species-sea_bunny = Coelhinho-do-mar
species-sea_bunny-fact = Jorunna parva é uma lesma-do-mar com menos de 2,5 cm. Suas orelhas de coelho são rinóforos que cheiram a água, seu pelo é um monte de bolinhas cheias de varetas chamadas cariofilídios, e seu rabinho fofo é um anel de brânquias em volta do bumbum. Ela pega emprestadas as toxinas das esponjas que come, então este coelhinho não é petisco.
species-snapping_shrimp = Camarão-pistola
species-snapping_shrimp-fact = O camarão-pistola fecha uma pinça enorme tão rápido que dispara um jato de água e uma bolha que, ao colapsar, atordoa as presas. Uma colônia estala tão alto que marinhas já usaram o barulho para esconder submarinos do sonar.
species-pearlfish = Peixe-pérola
species-pearlfish-fact = Peixes-pérola são peixes finos e sem escamas que passam o dia escondidos dentro de um pepino-do-mar, entrando pela parte de trás. À noite saem para caçar camarõezinhos, e algumas espécies comem o anfitrião por dentro.
species-giant_triton = Tritão-gigante
species-giant_triton-fact = O tritão-gigante é um dos poucos animais que comem a estrela-coroa-de-espinhos, e há milhares de anos as pessoas sopram sua concha como trombeta.
species-humphead_wrasse = Bodião-napoleão
species-humphead_wrasse-fact = O bodião-napoleão pode chegar a uns dois metros de comprimento e é um dos poucos peixes que comem a tóxica estrela-coroa-de-espinhos.
species-reef_shark = Tubarão-de-pontas-negras
species-reef_shark-fact = O tubarão-de-pontas-negras caça em lagoas tão rasas que suas nadadeiras dorsais de ponta preta muitas vezes ficam para fora da água.
species-giant_squid = Lula-gigante
species-giant_squid-fact = A lula-gigante tem olhos do tamanho de um prato, os maiores de qualquer animal. Como toda lula, seu esôfago passa pelo meio do cérebro em forma de rosquinha, então ela precisa cortar cada refeição em pedacinhos ou arriscar a pior dor de cabeça possível.
species-elephant_seal = Elefante-marinho-do-norte
species-elephant_seal-fact = Elefantes-marinhos mergulham além de 1.500 metros e tiram cochilos na descida, girando como uma folha caindo enquanto dormem pesado. No mar, eles se viram com cerca de duas horas de sono por dia.
species-swordfish = Peixe-espada
species-swordfish-fact = O peixe-espada tem um órgão aquecedor ao lado dos olhos que mantém olhos e cérebro até 15 °C mais quentes que a água, então ele enxerga nítido no frio das profundezas. Os adultos não têm dentes nem escamas, só a espada.
species-mahi_mahi = Dourado
species-mahi_mahi-fact = O dourado está entre os peixes que crescem mais rápido no mar e pode se reproduzir com quatro ou cinco meses. Ele adora ficar à toa embaixo de qualquer coisa que boie, de troncos a lixo à deriva, então os pescadores constroem jangadas só para ele ficar por perto.
species-sea_lion = Leão-marinho-da-califórnia
species-sea_lion-fact = Uma leoa-marinha-da-califórnia chamada Ronan aprendeu a balançar a cabeça no ritmo da música, até em canções que nunca tinha ouvido. Até então, os cientistas achavam que só imitadores vocais, como papagaios e pessoas, conseguiam acompanhar o ritmo.
species-sperm_whale = Cachalote
species-sperm_whale-fact = Os cachalotes produzem os sons mais altos de qualquer animal, estalos de cerca de 230 decibéis, e têm o maior cérebro da Terra. Eles cochilam pendurados na vertical na água, como uma floresta de toras enormes tirando uma soneca.
species-cuvier_beaked_whale = Baleia-bicuda-de-cuvier
species-cuvier_beaked_whale-fact = As baleias-bicudas-de-cuvier têm os recordes de mergulho dos mamíferos: 2.992 metros de profundidade, e uma ficou submersa por 3 horas e 42 minutos. Só os machos adultos têm dentes, apenas dois, e usam para brigar, não para comer.
species-blue_whale = Baleia-azul
species-blue_whale-fact = A baleia-azul é o maior animal que já existiu, e funciona à base de krill do tamanho de um clipe de papel. Uma grande consegue engolir umas 16 toneladas num dia bom.
species-humpback_whale = Baleia-jubarte
species-humpback_whale-fact = As jubartes sopram espirais de bolhas que prendem os peixes como uma rede e depois sobem pelo meio de boca aberta. Os machos cantam músicas longas, e um hit novo e grudento pode passar de baleia em baleia por um oceano inteiro.
species-common_dolphin = Golfinho-comum
species-common_dolphin-fact = Golfinhos dormem com metade do cérebro de cada vez, mantendo um olho aberto. Os golfinhos-comuns viajam em supergrupos de mais de mil, o que dá um monte de golfinhos meio dormindo.
species-mako_shark = Tubarão-mako
species-mako_shark-fact = Os makos são os tubarões mais rápidos que se conhecem e conseguem saltar vários metros para fora da água. Alguns já caíram dentro de barcos de pesca, que não era bem como os pescadores planejavam pegar um.
species-blue_shark = Tubarão-azul
species-blue_shark-fact = Os tubarões-azuis percorrem bacias oceânicas inteiras e muitas vezes cruzam o Atlântico. As fêmeas têm a pele cerca de duas vezes mais grossa que a dos machos, porque o namoro dos tubarões envolve muita mordida.
species-great_white = Tubarão-branco
species-great_white-fact = O tubarão-branco é em parte de sangue quente e consegue manter o estômago uns 14 °C mais quente que o mar, o que ajuda a digerir uma foca mais rápido. Basicamente, uma panela de cozimento lento embutida.
species-tiger_shark = Tubarão-tigre
species-tiger_shark-fact = O tubarão-tigre come quase qualquer coisa. Já apareceram placas de carro e pneus no estômago deles, e os jovens beliscam passarinhos exaustos que caem no mar durante a migração.
species-bottlenose_dolphin = Golfinho-nariz-de-garrafa
species-bottlenose_dolphin-fact = Os golfinhos-nariz-de-garrafa têm assobios de assinatura que funcionam como nomes, e reconhecem os de velhos companheiros depois de 20 anos separados. A maioria de nós não consegue isso numa reunião de ex-alunos.
species-orca = Orca
species-orca-fact = As orcas caçam focas, tubarões, golfinhos e até baleias-azuis. Na África do Sul, duas orcas chamadas Port e Starboard matam tubarões-brancos e comem só o fígado, e os tubarões-brancos praticamente se mudaram da região.

## Olympus's challenges

goal-first_life-title = Faça-se a gosma
goal-first_life-text = Faça uma segunda espécie se estabelecer de vez.
goal-first_life-done = Vida! Tecnicamente. Zeus diz que bactéria não conta. Zeus está errado: elas inventaram a fotossíntese e a quimiossíntese.
goal-try_powers-title = Alongando os músculos
goal-try_powers-text = Use Terremoto, Agitar correntes e Semear as águas uma vez cada.
goal-try_powers-done = O fundo tremeu, as correntes se agitaram, a água cintilou. Anfitrite pede que você limpe o tridente.
goal-second_vent-title = Rache a crosta
goal-second_vent-text = Tenha duas fontes abertas ao mesmo tempo.
goal-second_vent-done = Duas fontes. Campos de fontes reais se agrupam ao longo das dorsais, então os vizinhos vão se sentir em casa.
goal-grazers-title = Algo que come algo
goal-grazers-text = Estabeleça qualquer espécie de nível 2.
goal-grazers-done = Uma cadeia alimentar com dois elos. Hades chama de "dupla alimentar".
goal-tubeworms-title = Penachos vermelhos
goal-tubeworms-text = Estabeleça vermes tubícolas gigantes.
goal-tubeworms-done = Vermes tubícolas não têm boca nem intestino. Deixam as bactérias de dentro comerem por eles. Muito nobre.
goal-five-title = Um mar modesto
goal-five-text = Tenha cinco espécies estabelecidas ao mesmo tempo.
goal-five-done = Cinco espécies. O Olimpo parou de rir e começou a apertar os olhos.
goal-krill-title = O krill chegou
goal-krill-text = Estabeleça o krill.
goal-krill-done = O krill chegou. Em algum lugar, uma baleia sente uma vaga esperança.
goal-both-title = Dois mundos
goal-both-text = Estabeleça três espécies nas fontes e três no mar aberto.
goal-both-done = Luz do sol e sulfeto, os dois trabalhando para você. Hélio está irritado por ser só metade da história.
goal-three_vents-title = Anel de fogo
goal-three_vents-text = Tenha três fontes abertas ao mesmo tempo.
goal-three_vents-done = Três fontes. Hefesto quer saber quem anda usando a forja dele.
goal-faces-title = Algo com cara
goal-faces-text = Estabeleça qualquer espécie de nível 3.
goal-faces-done = Um predador! Zeus parou de mandar raios e começou a mandar bilhetinhos.
goal-otters-title = Lontras, por favor
goal-otters-text = Estabeleça lontras-marinhas na costa do kelp.
goal-otters-done = As lontras comem os ouriços, os ouriços param de comer o kelp, o kelp volta. Ecólogos chamam isso de cascata trófica. As lontras chamam de almoço.
goal-lanternfish-title = Turno da noite
goal-lanternfish-text = Estabeleça peixes-lanterna.
goal-lanternfish-done = Os peixes-lanterna sobem toda noite aos bilhões. Operadores de sonar já os confundiram com o fundo do mar.
goal-ten-title = Um mar de verdade
goal-ten-text = Tenha dez espécies estabelecidas ao mesmo tempo.
goal-ten-done = Dez espécies. Deméter pergunta se você aceita aprendizes.
goal-raise-title = Paisagismo
goal-raise-text = Erga o leito do mar em algum lugar. Novos baixios são novos lares para kelp e corais.
goal-raise-done = Nos mitos você arrancou um pedaço de Cós para jogar num gigante, e ele virou a ilha de Nísiros. Um banco raso é mais amigável com a vizinhança. Os de verdade, como o Banco de Georges, são pontos quentes de pesca.
goal-triton-title = Xará
goal-triton-text = Estabeleça tritões-gigantes no recife.
goal-triton-done = Tritões-gigantes! Eles comem estrelas-coroa-de-espinhos, e suas conchas dão uma ótima trombeta. Eu que o diga, Senhor.
goal-three_gardens-title = Cinco jardins
goal-three_gardens-text = Estabeleça três espécies em cada um: fontes, exsudações, mar aberto, kelp e recife.
goal-three_gardens-done = Fontes, exsudações, mar aberto, kelp e recife, tudo seu. Anfitrite começou a chamar de "nosso" oceano.
goal-fifteen-title = Fervilhando
goal-fifteen-text = Tenha quinze espécies estabelecidas ao mesmo tempo.
goal-fifteen-done = Quinze espécies. O Olimpo parou oficialmente de rir.
goal-copepods-title = Pequenos mas poderosos
goal-copepods-text = Estabeleça copépodes.
goal-copepods-done = Os copépodes talvez sejam os animais mais numerosos da Terra. Muitos sobem centenas de metros toda noite para comer e descem de novo ao amanhecer.
goal-abalone-title = Caracol de luxo
goal-abalone-text = Estabeleça abalone-vermelho.
goal-abalone-done = O abalone-vermelho é o maior do mundo, com conchas de até uns 30 cm. Tecnicamente, ainda é um caracol marinho.
goal-parrotfish-title = Fábricas de areia
goal-parrotfish-text = Estabeleça peixes-papagaio.
goal-parrotfish-done = Os peixes-papagaio raspam algas da rocha de coral e soltam a rocha moída como areia. Um grande produz centenas de quilos por ano. Aproveite a praia.
goal-seep_tubeworms-title = Penachos frios
goal-seep_tubeworms-text = Estabeleça vermes tubícolas de exsudação.
goal-seep_tubeworms-done = Os vermes tubícolas das exsudações crescem muito devagar. Acredita-se que alguns vivam mais de 250 anos, entre os animais mais longevos conhecidos.
goal-open_six-title = Deserto azul em flor
goal-open_six-text = Tenha seis espécies de mar aberto estabelecidas.
goal-open_six-done = Quase todo o mar aberto é um deserto azul pobre em nutrientes. Seis espécies aqui já é uma multidão.
goal-kelp_four-title = Floresta submarina
goal-kelp_four-text = Tenha quatro espécies da floresta de kelp estabelecidas.
goal-kelp_four-done = A alga-gigante pode crescer cerca de meio metro por dia, uma das coisas que crescem mais rápido na Terra.
goal-reef_four-title = Recife com vista
goal-reef_four-text = Tenha quatro espécies do recife de coral estabelecidas.
goal-reef_four-done = Os recifes de coral cobrem bem menos de um por cento do fundo do mar, mas abrigam cerca de um quarto das espécies marinhas conhecidas.
goal-seep_garden-title = Lama com pulso
goal-seep_garden-text = Tenha quatro espécies das exsudações frias estabelecidas.
goal-seep_garden-done = Quatro espécies vivendo do gás que vaza da lama. Os micróbios das exsudações comem boa parte desse metano antes que ele chegue ao ar.
goal-bait_ball-title = Cardume-isca
goal-bait_ball-text = Estabeleça anchovetas.
goal-bait_ball-done = As anchovetas se juntam em bolas apertadas quando caçadas, assim cada peixe tem menos chance de ser o comido. A união faz a força, quase sempre.
goal-hagfish-title = Hora da gosma
goal-hagfish-text = Estabeleça peixes-bruxa.
goal-hagfish-done = Um peixe-bruxa enche um balde de gosma em segundos. Tubarões que mordem um costumam recuar engasgados.
goal-osedax-title = Bom apetite ósseo
goal-osedax-text = Estabeleça vermes come-ossos na carcaça de baleia.
goal-osedax-done = Os vermes Osedax não têm boca nem intestino. Dissolvem o osso da baleia com ácido e deixam as bactérias das suas raízes fazerem a digestão. Só as fêmeas crescem tanto; os machos são minúsculos e vivem dentro delas.
goal-big_game-title = Caça grossa
goal-big_game-text = Estabeleça qualquer espécie de nível 5.
goal-big_game-done = Chegou algo grande o bastante para comer um atum. Zeus perguntou, bem casualmente, se morde.
goal-leviathan-title = Leviatã
goal-leviathan-text = Estabeleça qualquer animal de nível 6: uma baleia, um golfinho, uma orca ou um grande tubarão.
goal-leviathan-done = Um superpredador no seu mar. Zeus ficou muito quieto. Hera diz que esse é o som da inveja.

## Settings screen

settings-title = Configurações
settings-open = Configurações
settings-done = Pronto
settings-reset-tab = Redefinir esta página
settings-on = Ligado
settings-off = Desligado
settings-tab-general = Geral
settings-tab-audio = Áudio
settings-tab-display = Tela
settings-tab-controls = Controles
settings-general-language = Idioma
settings-general-autosave = Salvamento automático
settings-general-where = As configurações são salvas em:
settings-audio-master = Volume geral
settings-audio-music = Música
settings-audio-ambience = Mar ambiente
settings-audio-effects = Efeitos sonoros
settings-audio-mute = Silenciar tudo
settings-audio-life = Vida marinha
settings-audio-background = Silenciar em segundo plano
settings-audio-note = O mar ambiente é o murmúrio da água e os chamados distantes. A vida marinha é o som das espécies que se estabeleceram no seu mar.
settings-tab-graphics = Gráficos
settings-graphics-preset = Qualidade
settings-graphics-low = Baixa
settings-graphics-medium = Média
settings-graphics-high = Alta
settings-graphics-custom = Personalizada
settings-graphics-scale = Resolução de renderização
settings-graphics-aa = Suavizar bordas
settings-graphics-bloom = Brilho
settings-graphics-particles = Neve marinha e raios de luz
settings-graphics-distance = Distância das criaturas
settings-graphics-crowds = Criaturas por zona
settings-graphics-haze = Névoa distante
settings-graphics-frame-cap = Limite de quadros
settings-graphics-unlimited = Sem limite
settings-graphics-fps = { $fps } fps
settings-graphics-background = Economizar energia pausado ou em segundo plano
settings-graphics-power-gpu = Usar a placa de vídeo econômica
settings-graphics-power-note = Em notebooks com duas placas de vídeo, a econômica gasta menos bateria, mas desenha menos quadros. A mudança vale na próxima vez que você abrir o Sea Keeper.
settings-graphics-note = Configurações mais baixas ajudam computadores mais lentos. Abaixo de 100%, o mar é desenhado com menos pixels e esticado, e o texto continua nítido.
settings-display-mode = Modo da janela
settings-display-windowed = Janela
settings-display-borderless = Tela cheia sem bordas
settings-display-fullscreen = Tela cheia
settings-display-resolution = Tamanho da janela
settings-display-resolution-note = O tamanho da janela só vale no modo janela.
settings-display-vsync = Sincronização vertical
settings-display-ui-scale = Tamanho da interface
settings-camera-rotate = Velocidade de giro da câmera
settings-camera-zoom = Velocidade de zoom da câmera
settings-camera-pan = Velocidade de movimento da câmera
settings-camera-invert = Inverter arrasto vertical
settings-controls-press = Aperte uma tecla...
settings-controls-help =
    Clique em uma tecla e aperte a nova (Esc cancela). Se a tecla já estiver em uso, as duas trocam de lugar.
    Fixos: arrastar com botão direito gira, roda dá zoom, arrastar com botão do meio move, Shift+clique continua mirando, Esc cancela ou abre o menu.
action-pan-forward = Mover para frente
action-pan-back = Mover para trás
action-pan-left = Mover para a esquerda
action-pan-right = Mover para a direita
action-rise = Subir câmera
action-sink = Descer câmera
action-turn-left = Virar à esquerda
action-turn-right = Virar à direita
action-center = Centralizar na zona
action-power-1 = Sacudir a terra
action-power-2 = Agitar as correntes
action-power-3 = Semear as águas
action-power-4 = Erguer o leito marinho
action-pause = Pausar
action-speed-1 = Velocidade 1x
action-speed-3 = Velocidade 3x
action-speed-10 = Velocidade 10x
action-speed-30 = Velocidade 30x
action-overlay = Trocar camada
action-shallower = Ver mais raso
action-deeper = Ver mais fundo
action-quicksave = Salvamento rápido
action-quickload = Carregamento rápido
action-mute = Mudo
action-hide-hud = Ocultar a interface
hud-hidden-hint = Interface oculta. Clique ou aperte uma tecla para trazê-la de volta.
key-space = Espaço
action-tilt-up = Inclinar para cima
action-tilt-down = Inclinar para baixo
action-prev-power = Poder anterior
action-next-power = Próximo poder
action-cycle-speed = Mudar velocidade
action-drawer = Abrir ou fechar a gaveta
action-codex = Códice
settings-controls-keyboard = Teclado e mouse
settings-controls-controller = Controle
settings-controller-connected = Controle conectado: { $name }
settings-controller-none = Nenhum controle encontrado. Conecte ou pareie um e ele funciona na hora.
settings-controller-cursor = Velocidade do cursor
settings-controller-swap = Trocar analógicos
settings-controller-layout =
    Analógico esquerdo: cursor (empurre até a borda para mover)  |  Analógico direito: mover, ou rolar um painel  |  LT/RT: zoom
    A: clicar  |  B: voltar  |  Start: menu
settings-controller-layout-swapped =
    Analógico direito: cursor (empurre até a borda para mover)  |  Analógico esquerdo: mover, ou rolar um painel  |  LT/RT: zoom
    A: clicar  |  B: voltar  |  Start: menu
settings-controller-press = Aperte um botão...
settings-controller-help =
    Clique numa ação e aperte o botão novo (B cancela). Um botão já em uso troca de lugar, e o × o remove.
    Os nomes seguem o controle do Xbox: A = X, B = Bola, X = Quadrado, Y = Triângulo.

## New interface (Sea Keeper UI)

menu-kicker = POSEIDON
menu-choose = Escolha onde a vida começa
menu-suggested = Comece aqui
branch-blurb-vents = Fumaça preta e quente numa dorsal oceânica. Bactérias comem sulfeto, e vermes tubícolas cultivam as bactérias.
branch-blurb-open = Água azul e ensolarada com plâncton à deriva. Revire o fundo e alimente a floração.
branch-blurb-kelp = Uma costa fria e rochosa com uma floresta debaixo d'água. Fique de olho nos ouriços.
branch-blurb-seeps = Gás natural vazando da lama de um talude. Lento, constante e muito fedido.
branch-blurb-reef = Quente, clara e lotada. Os corais constroem a cidade, e as ondas de calor derrubam.
branch-energy = Funciona com: { $energy }
branch-energy-vents = sulfeto das fontes hidrotermais
branch-energy-open = luz do sol
branch-energy-kelp = luz do sol e ressurgência
branch-energy-seeps = metano da lama
branch-energy-reef = luz do sol e água quente
difficulty-gentle = Início tranquilo
difficulty-steady = Normal
difficulty-hard = Desafiador
top-glory = { $glory } de Glória
top-glory-income = +{ $income } por estação
top-season = { $season }, ano { $year }
top-settled =
    { $count ->
        [one] { $count } espécie estabelecida
       *[other] { $count } espécies estabelecidas
    }
top-settled-sub = { $arriving } se estabelecendo, { $could } podem chegar
btn-layers = Camadas
btn-cutaway = Corte
btn-cutaway-to = Cortar até { $band }
power-cost = { $cost } de Glória
power-needs = Precisa de { $cost } de Glória
power-recharging =
    { $seasons ->
        [one] Volta em { $seasons } estação
       *[other] Volta em { $seasons } estações
    }
aim-title = { $power }
aim-click = Clique para usar aqui (-{ $cost } de Glória)
aim-cancel = Esc cancela. Segure Shift para continuar mirando.
aim-place-touch = Arraste a área para movê-la e depois toque no sinal de confirmação para usar aqui.
power-tip-click = Clique para mirar e depois clique no mar.
power-tip-tap = Toque para mirar, toque no mar para posicionar e toque no sinal de confirmação para usar.
aim-look-earth-shake = Procure: a dorsal no meio, ou um monte claro no talude oeste.
aim-look-stir-currents = Procure: água funda ao lado de água rasa e ensolarada.
aim-look-seed-waters = Procure: água ensolarada com pouco ferro ou sílica (Camadas mostra).
aim-look-raise-seabed = Procure: água funda que você queira transformar em parcel.
cant-do-title = Isso não dá, meu senhor
hover-zone = Zona { $x }, { $y }
hover-zone-sub = { $depth } m de profundidade, { $count } espécies vivem aqui
hover-click = Clique para ver esta zona
legend-where = Mostrando a camada { $band }
legend-low = baixo
legend-high = alto
legend-dark = escuro
legend-full-sun = sol pleno
legend-light-note = Escala logarítmica. As algas precisam de cerca de 1% da luz da superfície.
layer-off = Sem camada
layer-nitrate = Nitrato (N)
layer-iron = Ferro (Fe)
layer-silica = Sílica (Si)
layer-sulfide = Sulfeto (H2S)
layer-temperature = Temperatura
layer-light = Luz solar
layer-species = Onde vive a espécie escolhida
challenge-next = Próximo desafio
challenge-progress = { $have } de { $need }
challenge-reward = +{ $reward } de Glória
challenge-more =
    { $count ->
        [one] Mais { $count } desafio esperando
       *[other] Mais { $count } desafios esperando
    }
tier-chip = N{ $tier }
type-producer = Produtor solar
type-chemo = Quimiossintético
type-symbiont = Hospedeiro simbionte
type-grazer = Herbívoro
type-scavenger = Necrófago
type-predator = Predador
food-detritus = detritos (neve marinha)
food-sulfide = sulfeto
sp-scouting = Explorando: { $count } de { $needed } boas estações seguidas
sp-settling = Se estabelecendo: { $count } de { $needed } estações acima de { $mvp }
sp-settling-cover = Se estabelecendo: { $count } de { $needed } estações com o suficiente para ficar
sp-cooldown =
    { $seasons ->
        [one] Foi embora por enquanto. Pode tentar de novo em { $seasons } estação.
       *[other] Foi embora por enquanto. Pode tentar de novo em { $seasons } estações.
    }
sp-locked = A comida dela precisa se estabelecer primeiro.
sp-locked-tier = Animais grandes só aparecem num mar onde uma espécie de nível { $tier } já se estabeleceu.
sp-population = População { $count } (precisa de { $mvp } para ficar)
sp-cover = { $times }× o que precisa para ficar
sp-food = Comida:
sp-food-plenty = de sobra ({ $percent }%)
sp-food-some = alguma ({ $percent }%)
sp-food-scarce = pouca ({ $percent }%)
sp-eats = Come
sp-energy = { $energy } e nutrientes
sp-eaten-by = Comido por
sp-history = População, últimas estações
sp-fact = Fato real
sp-show-map = Mostrar onde vive
codex-title = Códice
codex-sub = Todas as espécies deste mar, por nível. Escolha uma para ver o que ela come e quem come ela.
codex-close = Fechar
codex-count = { $settled }/{ $total }
codex-eats = comida da escolhida
codex-eaten-by = come a escolhida
codex-pick = Escolha uma espécie para ver os detalhes.
codex-details = Detalhes no painel lateral
drawer-zone = Zona
drawer-species = Espécie
drawer-pick-zone = Clique numa zona do mar para ver a água e a vida dela.
drawer-pick-species = Escolha uma espécie numa zona, no registro ou no códice.
zone-title = Zona { $x }, { $y }
zone-depth = { $depth } m de profundidade
zone-chip-vent = Fonte ativa
zone-chip-ice = Coberto de gelo
zone-chip-seep = Exsudação
zone-chip-seep-dormant = Exsudação adormecida
zone-life-count =
    { $count ->
        [one] { $count } espécie
       *[other] { $count } espécies
    }
zone-temp = { $temp } °C
zone-light = { $percent }% de luz
zone-light-dark = sem luz
zone-water = Água
zone-life = Vida
zone-count = indivíduos
zone-cover = cobertura
chem-nitrate = Nitrato
chem-iron = Ferro
chem-silica = Sílica
chem-sulfide = Sulfeto
chem-methane = Metano
level-trace = traços
level-low = pouco
level-medium = médio
level-rich = rico
level-plenty = muito
log-title = Registro de Tritão
log-empty = Nada aqui ainda.
log-note = Tritão
log-filter-all = Tudo
log-filter-life = Vida
log-filter-earth = Terra
log-filter-seasons = Estações
log-filter-olympus = Olimpo
log-filter-trouble = Problemas
log-when = { $season }, ano { $year }
log-show-me = Me mostra
log-about = Espécie
log-season = Nova estação: { $season }
log-arrived = { $species } avistados
log-spread = { $species } encontraram um novo lar
log-established = { $species } estabelecidos
log-failed = { $species } foram embora
log-collapsed = { $species } despencando
log-recolonizing = { $species } sumiram
log-vent-opened = Nova fonte
log-seep-woken = Exsudação despertou
log-vent-sealed = Fonte selada
log-vent-waning = Fonte enfraquecendo
log-vent-died = Fonte esfriou
log-storm = Tempestade
log-heatwave = Onda de calor
log-goal = Desafio cumprido: { $title } (+{ $reward })
log-stir = Correntes agitadas
log-seed = Águas semeadas
log-raise = Leito marinho elevado
guide-step = Dicas de Tritão, { $n } de { $total }
guide-next = Próximo
guide-finish = Pronto
guide-skip = Pular dicas
guide-welcome-title = Bem-vindo, Poseidon
guide-welcome-vents = Seu mar começa numa fonte quente na dorsal, onde bactérias vivem de sulfeto. Todo o resto precisa ser atraído, e você não manda em um peixe sequer. Você molda a água; a vida decide.
guide-welcome-open = Seu mar começa em mar aberto e ensolarado, com algumas diatomáceas. Todo o resto precisa ser atraído, e você não manda em um peixe sequer. Você molda a água; a vida decide.
guide-welcome-kelp = Seu mar começa numa costa rochosa e fria onde o kelp se firmou. Todo o resto precisa ser atraído, e você não manda em um peixe sequer. Você molda a água; a vida decide.
guide-welcome-seeps = Seu mar começa num talude onde gás vaza da lama e micróbios comem esse gás. Todo o resto precisa ser atraído, e você não manda em um peixe sequer. Você molda a água; a vida decide.
guide-welcome-reef = Seu mar começa em águas quentes do sul onde os corais se instalaram. Todo o resto precisa ser atraído, e você não manda em um peixe sequer. Você molda a água; a vida decide.
guide-power-title = Use um poder
guide-power = Escolha um poder na barra de baixo (ou aperte o número dele) e clique no mar. A dica ao lado do cursor diz o que ele vai fazer ali e quanto custa.
guide-speed-title = Deixe o tempo correr
guide-speed = A vida anda em estações. Acelere o tempo para 3x ou mais com os botões no canto superior direito.
guide-scout-title = Veja quem pode vir
guide-scout = Abra o códice, ou clique numa espécie no painel lateral, para ver de que comida ela precisa antes de se mudar.
guide-done-title = O mar é seu
guide-done = Siga o próximo desafio no canto superior esquerdo. O registro de Tritão conta o que aconteceu, e Me mostra leva você até lá.
## Poderes novos: nomes, ajuda, erros, avisos

power-halcyon-days = Dias halcyônicos
power-spring-tide = Maré de sizígia
power-serpentine-vent = Fonte serpentina
power-shrug-shelf = Sacudir a plataforma
power-aeolus-winds = Ventos de Éolo
power-tritons-conch = Concha de Tritão
power-proteus = Consultar Proteu
power-help-halcyon-days = Dias halcyônicos (só no inverno): nenhuma tempestade numa área de 7x7 por uma estação. No mito, Éolo acalmava os ventos por 14 dias em torno do solstício de inverno para que sua filha Alcíone, transformada em martim-pescador, fizesse ninho no mar. Use para proteger as algas e os recém-chegados frágeis.
power-help-spring-tide = Maré de sizígia (só na lua nova ou cheia): mistura forte de maré na plataforma rasa de uma área de 7x7 por duas semanas, e um pouco em águas profundas. Na lua nova e na cheia o sol e a lua puxam alinhados, e a maré solar, cerca de metade da lunar, se soma. Veja a lua na barra de cima.
power-help-serpentine-vent = Fonte serpentina: abre uma fonte fria e alcalina, sem magma, onde a água do mar reage com rocha do manto. Rende cerca de um terço de uma fumarola negra, mas nunca morre. O campo real de Lost City está ativo há mais de 120 mil anos, e sua maior chaminé se chama Poseidon.
power-help-shrug-shelf = Sacudir a plataforma: mire na borda da plataforma para mandar uma avalanche de lama submarina ladeira abaixo. Quase todo o detrito dali, e metade da vida do fundo, despenca na coluna vizinha mais funda como comida para necrófagos. Em 1929 uma delas, perto da Terra Nova, correu a 60-100 km/h e rompeu 12 cabos transatlânticos.
power-help-aeolus-winds = Ventos de Éolo: clique na metade do mapa que deve ter ressurgência. Por um ano o vento empurra a água da superfície para o largo, e água funda e rica sobe para substituí-la, como na Califórnia e no Peru. A outra metade recebe menos.
power-help-tritons-conch = Concha de Tritão: Tritão toca o som de um recife saudável sobre uma área de 5x5 por duas estações. Ali, os fundadores contam as boas estações duas vezes mais rápido. Tocar gravações de recifes saudáveis em recifes danificados de fato dobrou os peixes que chegaram.
power-help-proteus = Consultar Proteu: o velho do mar, que pastoreia as focas de Poseidon, tem que dizer a verdade se você o segurar enquanto ele muda de forma. Ele prevê as tempestades e ondas de calor da próxima estação, as fontes prestes a morrer e quais fundadores estão a uma boa estação de chegar.
err-locked = Esse poder ainda não foi desbloqueado
err-wrong-season = Isso só funciona no { $season }
err-needs-spring-tide = Isso só funciona na lua nova ou cheia
err-no-slope = Não há água mais funda ao lado para a lama escorregar
err-vent-here = Já existe uma fonte aqui
moon-new = Lua nova (sizígia)
moon-waxing = Lua crescente
moon-full = Lua cheia (sizígia)
moon-waning = Lua minguante
feed-halcyon = O vento cai. Em algum lugar um martim-pescador faz ninho em alto-mar, que não é assim que martins-pescadores funcionam, mas é um mito.
feed-spring-tide = O sol e a lua puxam juntos. A maré inunda a plataforma e a revira de cima a baixo.
feed-shrug = A borda da plataforma desaba. Um rio de lama desce trovejando a ladeira, e os necrófagos lá embaixo põem a mesa.
feed-aeolus = Éolo abre seu odre de ventos. Uma costa vai ter ressurgência o ano todo; a outra vai ficar emburrada.
feed-conch = Tritão sopra a concha. Soa como camarões-pistola e peixes resmungões, o que para uma larva quer dizer lar.
unlock-line-raise = Agora o próprio leito do mar é seu para erguer.
unlock-line-halcyon = Éolo ficou impressionado por você usar três poderes sem quebrar nada. Ele te empresta mares calmos de inverno.
unlock-line-spring-tide = Selene reparou no quanto você remexe o mar. Ela vai alinhar a lua para você.
unlock-line-serpentine = Você aprendeu o jeito lento de fazer uma fonte: jogue água do mar em rocha do manto e espere.
unlock-line-shrug = Alguma coisa lá no fundo quer lama. Você pode atender.
unlock-line-aeolus = Um predador com cara! Éolo quer ver o que acontece com mais vento a favor. Ele vai emprestar o vento predominante, um ano de cada vez.
unlock-line-conch = Tritão desenterrou sua velha concha. Agora que há animais aqui, ele pode chamar mais com o som de um recife movimentado.
unlock-line-proteus = Proteu decidiu que seu mar merece ser vigiado. Segure firme e ele contará o futuro.
feed-prophecy = Proteu, depois de virar leão, serpente e leopardo: "{ $lines }"
prophecy-no-storms = Nenhuma tempestade na próxima estação.
prophecy-storms =
    { $count ->
        [one] Uma tempestade na próxima estação.
       *[other] { $count } tempestades na próxima estação.
    }
prophecy-heatwave = Uma onda de calor está chegando.
prophecy-vents =
    { $count ->
        [one] Uma fonte vai morrer em até duas estações.
       *[other] { $count } fontes vão morrer em até duas estações.
    }
prophecy-arrivals = Quase aqui: { $species }.
action-power-5 = Dias halcyônicos
action-power-6 = Maré de sizígia
action-power-7 = Fonte serpentina
action-power-8 = Sacudir a plataforma
action-power-9 = Ventos de Éolo
action-power-10 = Concha de Tritão
action-power-11 = Consultar Proteu
aim-look-halcyon-days = Procure: algas ou recém-chegados que uma tempestade de inverno destruiria.
aim-look-spring-tide = Procure: água rasa de plataforma, na lua nova ou cheia.
aim-look-serpentine-vent = Procure: qualquer fundo profundo sem fonte. Ela é fraca, então ponha perto de algo que precise dela.
aim-look-shrug-shelf = Procure: a borda onde a plataforma cai para águas profundas.
aim-look-aeolus-winds = Procure: a metade do mapa que você quer rica o ano todo.
aim-look-tritons-conch = Procure: a área onde você quer que fundadores cheguem.
aim-look-proteus = Procure: qualquer lugar. Ele vê o mar inteiro.
log-halcyon = Dias halcyônicos
log-spring-tide = Maré de sizígia
log-shrug = A plataforma deslizou
log-aeolus = Sopram os ventos de Éolo
log-conch = Concha de Tritão
log-power-unlocked = Poder novo: { $name }
log-prophecy = Proteu fala

# Endgames and whale fall
start-whalefall = Queda de baleia
tab-whalefall = Baleia
branch-whalefall = queda de baleia
branch-blurb-whalefall = Uma baleia morta na planície abissal. Os necrófagos a limpam, os vermes comem os ossos e a gordura vira uma fonte hidrotermal minúscula.
branch-energy-whalefall = uma carcaça de baleia, depois o sulfeto dela
branch-locked-whalefall = Estabeleça uma baleia em qualquer partida para liberar este início.
opening-whalefall = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Uma das suas baleias afundou até a planície abissal, e os peixes-bruxa já estão a caminho. Ela vai alimentar o fundo por décadas se você for rápido.
guide-welcome-whalefall = Seu mar começa numa carcaça de baleia no fundo profundo. Primeiro ela alimenta os necrófagos, depois os comedores de ossos, depois tapetes que adoram sulfeto, e um dia sobram só os ossos. Antes disso, sacuda a dorsal e acorde as exsudações.
log-whalefall = Uma queda de baleia
feed-whalefall = Uma carcaça de baleia pousou no fundo do mar. Primeiro os necrófagos, depois os vermes de osso, depois décadas de sulfeto.
log-whalefall-unlocked = Novo início: Queda de baleia
feed-whalefall-unlocked = Sua primeira baleia se estabeleceu. A partir da próxima partida, você pode começar numa baleia afundada.
log-endgame = O Olimpo se rende: { $title } (+{ $reward })
endgame-won = Conquistado
triumph-kicker = O Olimpo se rende
triumph-reward = +{ $reward } de Glória
triumph-laurels = { $count } de { $total } finais conquistados neste mar. Cada um é um louro que soma Glória inicial a todas as partidas futuras.
triumph-continue = Continuar reinando
menu-laurels = Louros: { $count } (+{ $glory } de Glória inicial)
log-laurels = Seus louros: { $count }, valendo +{ $glory } de Glória inicial.

species-whalefall_bacteria = Bactérias dos ossos
species-whalefall_bacteria-fact = Um esqueleto de baleia pode ser até 60% gordura. As bactérias decompõem essa gordura e liberam sulfeto, e os ossos viram uma fonte hidrotermal minúscula que funciona por décadas.
species-osedax = Verme come-ossos
species-osedax-fact = Os vermes Osedax não têm boca nem intestino. Eles perfuram o osso de baleia com raízes que secretam ácido, e as fêmeas carregam dezenas de machos anões microscópicos dentro do corpo.
species-whalefall_amphipod = Anfípode necrófago
species-whalefall_amphipod-fact = Os necrófagos encontram uma baleia recém-afundada em poucas horas e juntos arrancam dezenas de quilos de carne por dia. Os anfípodes chegam em enxames de milhares.
species-whalefall_mussel = Mexilhão de baleia
species-whalefall_mussel-fact = Os pequenos mexilhões Idas dos ossos de baleia são parentes próximos dos mexilhões de fontes hidrotermais e exsudações. As baleias afundadas podem ter sido as pedras de travessia que eles usaram para se espalhar pelo mar profundo.
species-king_crab = Caranguejo-real das profundezas
species-king_crab-fact = Os caranguejos-reais evoluíram de caranguejos-eremitas. A evolução já transformou algo em caranguejo pelo menos cinco vezes separadas, e os biólogos chamam isso de carcinização.
species-sleeper_shark = Tubarão-dorminhoco
species-sleeper_shark-fact = O tubarão-da-groenlândia, um tubarão-dorminhoco, nada a menos de 3 km/h e pode viver cerca de 400 anos. Os cientistas calcularam a idade pelo radiocarbono do cristalino dos olhos.
endgame-abyssal_hunter-title = Caçador abissal
endgame-abyssal_hunter-text = Estabeleça cachalotes e baleias-bicudas-de-cuvier, os mergulhadores mais profundos da Terra.
endgame-abyssal_hunter-done = O Olimpo entrega o abismo. Uma baleia-bicuda-de-cuvier foi registrada descendo a 2.992 metros, e outra ficou 3 horas e 42 minutos submersa. Zeus não consegue prender a respiração nem durante os próprios discursos.
endgame-ocean_giant-title = Gigante do oceano
endgame-ocean_giant-text = Estabeleça uma grande baleia (azul ou jubarte) e golfinhos-comuns em mar aberto.
endgame-ocean_giant-done = O Olimpo entrega o mar aberto. A baleia-azul é o maior animal que se sabe ter existido, maior que qualquer dinossauro, e come bichos do tamanho de um clipe de papel. Zeus parou de se chamar de o grandão.
endgame-coastal_ruler-title = Senhor da costa
endgame-coastal_ruler-text = Estabeleça tubarões-brancos e golfinhos-nariz-de-garrafa na costa.
endgame-coastal_ruler-done = O Olimpo entrega a costa. Cada golfinho-nariz-de-garrafa tem um assobio próprio que funciona como nome, e ele responde quando outro golfinho o imita. Zeus desconfia que eles têm um para ele também.
endgame-orca_capstone-title = Lobos do mar
endgame-orca_capstone-text = Estabeleça orcas enquanto cada rota (profunda, mar aberto e costa) tem outro superpredador estabelecido.
endgame-orca_capstone-done = O Olimpo desiste. Na costa da África do Sul, duas orcas chamadas Port e Starboard caçam tubarões-brancos pelo fígado, e os tubarões fugiram da região. Zeus também fugiu da região.

## Worlds and saves
menu-new-game = Novo jogo
menu-new-game-sub = Dê nome a um mar novo e escolha onde a vida começa
menu-worlds = Mundos e jogos salvos
menu-worlds-sub = { $count ->
    [one] 1 mundo
   *[other] { $count } mundos
}
menu-back = Voltar
world-name = Nome do mundo
world-name-placeholder = Clique para dar nome, ou deixe com o mar
world-name-default = { $start } { $n }
worlds-empty = Ainda não há mundos. Comece um e ele fica guardado aqui.
worlds-missing = Esse mundo não existe mais. Talvez tenha sido apagado fora do jogo.
world-card-line = Jogado { $ago } · { $count ->
    [one] 1 save
   *[other] { $count } saves
}
world-detail-line = { $start } · mapa { $size } · começado { $ago }
world-rename = Renomear
world-rename-done = Salvar nome
world-rename-cancel = Cancelar
world-play = Jogar do save mais recente
world-delete = Apagar mundo
world-delete-confirm = Clique de novo para apagar de vez
world-saves = Saves
world-no-saves = Nenhum save neste mundo.
save-kind-auto = Salvamento automático
save-kind-quick = Save rápido
save-kind-manual = Salvo
save-row-line = Salvo { $ago } · { $glory } de Glória
save-load = Carregar
save-delete-confirm = Apagar?
delete-failed = Não foi possível apagar: { $error }
save-no-world = Este mar não fica guardado no disco, então não dá para salvar.
autosave-failed-title = Falha no salvamento automático
time-just-now = agora mesmo
time-minutes-ago = { $n ->
    [one] há 1 minuto
   *[other] há { $n } minutos
}
time-hours-ago = { $n ->
    [one] há 1 hora
   *[other] há { $n } horas
}
time-days-ago = { $n ->
    [one] há 1 dia
   *[other] há { $n } dias
}
settings-autosave-every = { $minutes ->
    [one] A cada minuto
   *[other] A cada { $minutes } minutos
}
game-menu-unsaved = Mar não salvo
game-menu-resume = Continuar
game-menu-save = Salvar jogo
game-menu-quit = Salvar e voltar ao título
game-menu-quit-unsaved = Voltar ao título
game-menu-quit-anyway = Sair sem salvar
game-menu-load = Carregar um save
## Momentos-chave: o jogo pausa e a câmera voa até as grandes estreias.
settings-tab-moments = Momentos-chave
settings-moments-intro = Quando algo grande acontece pela primeira vez, o jogo pausa e a câmera voa até lá, para você não perder nada.
settings-moments-enabled = Pausar em momentos-chave
settings-moments-zoom = Levar a câmera até lá
settings-moments-new-tier = Primeira chegada em um nível novo
settings-moments-tier-settled = A primeira espécie de um nível se estabelece
settings-moments-first-whale = Sua primeira baleia
settings-moments-apex = Chega um animal que um final exige
settings-moments-whale-fall = Sua primeira queda de baleia
settings-moments-challenge = Um desafio concluído
settings-moments-power = Um novo poder está pronto
settings-moments-every-species = Toda espécie nova (frequente)
moment-badge = Momento-chave · pausado
moment-tier = Nível { $tier }
moment-new-tier = Chega um nível novo
moment-tier-settled = O nível { $tier } cria raízes
moment-first-whale = Sua primeira baleia!
moment-apex = Um campeão para o Olimpo
moment-whale-fall = Sua primeira queda de baleia
moment-challenge = O Olimpo repara
moment-power = Um novo poder desperta
moment-species = Uma espécie nova
moment-carry-on = Continuar
moment-settings = Ajustes de momentos-chave

# Achievements
ach-unlocked = Conquista desbloqueada
ach-open = Conquistas
ach-title = Conquistas
ach-count = { $have } de { $total } conquistadas, em todos os seus mundos
ach-hidden = Continue jogando para descobrir.
ach-first_settler-title = Algo ficou
ach-first_settler-text = Estabeleça sua primeira espécie.
ach-first_challenge-title = O Olimpo percebe
ach-first_challenge-text = Cumpra um dos desafios do Olimpo.
ach-first_power-title = Tridente molhado
ach-first_power-text = Use um poder.
ach-all_powers-title = Arsenal completo
ach-all_powers-text = Desbloqueie todos os poderes em uma partida.
ach-tier_2-title = Pastadores
ach-tier_2-text = Estabeleça um animal de nível 2.
ach-tier_3-title = Caçadores
ach-tier_3-text = Estabeleça um predador de nível 3.
ach-tier_4-title = Peixe grande
ach-tier_4-text = Estabeleça um animal de nível 4.
ach-tier_5-title = Gigantes despertam
ach-tier_5-text = Estabeleça um animal de nível 5.
ach-tier_6-title = No topo da cadeia
ach-tier_6-text = Estabeleça um animal de nível 6.
ach-vents_tier_3-title = Fogo lá embaixo
ach-vents_tier_3-text = Chegue ao nível 3 em uma partida iniciada nas fontes termais.
ach-seeps_tier_3-title = Consolo frio
ach-seeps_tier_3-text = Chegue ao nível 3 em uma partida iniciada nas exsudações frias.
ach-ocean_tier_3-title = Azul sem fim
ach-ocean_tier_3-text = Chegue ao nível 3 em uma partida iniciada em mar aberto.
ach-kelp_tier_3-title = Guardião da floresta
ach-kelp_tier_3-text = Chegue ao nível 3 em uma partida iniciada na floresta de kelp.
ach-reef_tier_3-title = Construtor de recifes
ach-reef_tier_3-text = Chegue ao nível 3 em uma partida iniciada no recife de coral.
ach-whalefall_osedax-title = Comedores de ossos
ach-whalefall_osedax-text = Estabeleça vermes Osedax em uma partida iniciada em uma queda de baleia.
ach-species_25-title = Caderno de campo
ach-species_25-text = Estabeleça 25 espécies diferentes em todas as suas partidas.
ach-species_all-title = Códice completo
ach-species_all-text = Estabeleça todas as espécies pelo menos uma vez.
ach-settled_15-title = Águas movimentadas
ach-settled_15-text = Tenha 15 espécies estabelecidas ao mesmo tempo.
ach-settled_30-title = Fervilhando
ach-settled_30-text = Tenha 30 espécies estabelecidas ao mesmo tempo.
ach-year_10-title = Uma década no mar
ach-year_10-text = Chegue ao ano 10 em um mundo.
ach-year_50-title = Meio século
ach-year_50-text = Chegue ao ano 50 em um mundo.
ach-endgame_abyssal_hunter-title = Senhor das profundezas
ach-endgame_abyssal_hunter-text = Vença o final Caçador abissal.
ach-endgame_ocean_giant-title = Senhor do mar aberto
ach-endgame_ocean_giant-text = Vença o final Gigante do oceano.
ach-endgame_coastal_ruler-title = Senhor do litoral
ach-endgame_coastal_ruler-text = Vença o final Senhor da costa.
ach-endgame_orca_capstone-title = O mar das orcas
ach-endgame_orca_capstone-text = Vença o final Lobos do mar.
ach-all_laurels-title = Coroado de louros
ach-all_laurels-text = Vença todos os finais.
ach-sea_bunny-title = Pulinho
ach-sea_bunny-text = Estabeleça o coelhinho-do-mar.
ach-whale_fall_seen-title = Um presente lá de cima
ach-whale_fall_seen-text = Veja uma carcaça de baleia chegar ao fundo do mar.
ach-seep_woken-title = Acorde a exsudação
ach-seep_woken-text = Acorde uma exsudação fria com Terremoto.
ach-vents_5-title = Anel de fogo
ach-vents_5-text = Tenha cinco fontes termais abertas ao mesmo tempo.
ach-comeback-title = Segunda chance
ach-comeback-text = Faça uma espécie que sumiu voltar e se estabelecer de novo.
ach-prophecy-title = Segure firme
ach-prophecy-text = Ouça uma profecia de Proteu.
ach-all_challenges-title = O Olimpo ficou sem ideias
ach-all_challenges-text = Cumpra todos os desafios do seu início em uma partida.

## Photo mode

action-photo-mode = Modo foto
action-take-photo = Tirar uma foto
photo-title = Modo foto
photo-hint = { $pan } para se mover, { $updown } para subir e descer, Shift para ir mais rápido. Arraste com o botão direito para olhar ao redor, use a roda para deslizar. Clique no mar para focar. { $key } esconde este painel.
photo-filter = Filtro
photo-filter-natural = Natural
photo-filter-vivid = Vívido
photo-filter-warm = Quente
photo-filter-cool = Frio
photo-filter-noir = Noir
photo-filter-faded = Desbotado
photo-filter-abyss = Abismo
photo-filter-glow = Brilho
photo-blur = Profundidade de campo
photo-blur-off = Desligada
photo-blur-soft = Suave
photo-blur-strong = Forte
photo-focus = Foco
photo-focus-value = { $n }
photo-clarity = Clareza da água
photo-clarity-clear = Sem névoa
photo-percent = { $percent }%
photo-brightness = Luminosidade
photo-stops = { $n } EV
photo-fov = Campo de visão
photo-degrees = { $n }°
photo-tilt = Inclinação
photo-take = Tirar foto
photo-open-folder = Abrir pasta
photo-reset = Redefinir
photo-exit = Sair
photo-saved = Salva: { $name }
photo-save-failed = Não foi possível salvar a foto: { $error }
photo-open-failed = Não foi possível abrir a pasta: { $error }
# Visiting gods and pranks
god-poseidon = Poseidon
god-zeus = Zeus
god-hades = Hades
god-helios = Hélio
god-selene = Selene
god-demeter = Deméter
god-hephaestus = Hefesto
god-aeolus = Éolo
god-proteus = Proteu
god-athena = Atena
god-hermes = Hermes
god-aphrodite = Afrodite
god-apollo = Apolo
log-god-visits = { $god } dá uma passada
feed-visit-zeus = Zeus chegou montado na tempestade para ver você fracassar. Trouxe petiscos.
feed-visit-hades = Hades subiu do andar de baixo para reclamar do barulho. E para ver se chegou correspondência.
feed-visit-helios = Hélio estacionou a carruagem sobre a água mais quente e está admirando o próprio reflexo.
feed-visit-selene = Selene saiu com a lua cheia e decidiu que o mar inteiro está dando um show para ela.
feed-visit-demeter = Deméter veio inspecionar o seu jardim. Trouxe o próprio trigo, para comparar.
feed-visit-hephaestus = Hefesto sentiu o fundo rachar e veio ver quem está mexendo na forja dele.
feed-visit-aeolus = Éolo ouviu alguém brincando com os ventos dele e desceu com seu odre para ver se não faltava nenhum. Faltam dois.
feed-visit-proteus = Proteu subiu para contar as focas, como faz todo meio-dia. Já perdeu a conta.
feed-visit-athena = Atena passou com sua coruja para ver qual das suas criaturas é a inteligente. Ela desconfia que é ela mesma.
feed-visit-hermes = Hermes chegou antes que alguém o visse sair, e quer que todo mundo saiba disso.
feed-visit-aphrodite = Afrodite surgiu da espuma para escolher a criatura mais bonita do seu mar. Ela é a jurada e a favorita.
feed-visit-apollo = Apolo desceu com a lira para fazer um show. Ninguém pediu um show.
log-god-left = { $god } foi para casa
feed-god-left = { $god } ficou entediado e foi embora. Desta vez ninguém pregou uma peça nele.
log-prank-ready = { $species } está aprontando alguma
feed-prank-ready = { $species } está tramando algo pelas costas de { $god }. Toque nele para dar o sinal verde.
prank-scheming = Tramando...
prank-okay = Dar o sinal verde
prank-psst = Psiu. Vai lá.
log-prank = { $species } pregou uma peça em { $god } (+{ $glory })
feed-prank-again = { $species } fez de novo. { $god } não achou graça nenhuma.
prophecy-visitors = Vêm fazer uma visita: { $gods }.
codex-pranks-tab = Livro de pegadinhas
codex-pranks-vs = contra
codex-pranks-sub = Todas as pegadinhas que suas criaturas já pregaram no Olimpo, em qualquer partida.
codex-pranks-locked = Ainda não. { $species } precisa viver perto de { $god } durante uma visita.
god-when-zeus = Desce com as tempestades.
god-when-hades = Sobe quando uma baleia cai ou uma fonte morre.
god-when-helios = Vem no verão e nas ondas de calor.
god-when-selene = Às vezes vem na lua cheia.
god-when-demeter = Vem no inverno julgar o seu jardim.
god-when-hephaestus = Vem quando o fundo do mar racha.
god-when-aeolus = Vem quando alguém mexe com os ventos ou as correntes.
god-when-proteus = Vem quando Proteu é consultado ou quando focas se estabelecem.
god-when-athena = Vem no outono ou quando uma criatura esperta se estabelece.
god-when-hermes = Vem na primavera ou quando um caçador veloz se estabelece.
god-when-aphrodite = Vem na primavera ou quando uma criatura bonita se estabelece.
god-when-apollo = Vem no verão, pela concha ou quando um cantor se estabelece.
prank-otter_bolt-line = Bela bigorna, Zeus.
prank-otter_bolt = A lontra-marinha quebrou um ouriço no raio de Zeus e depois guardou o raio debaixo do braço para mais tarde. Lontras-marinhas de verdade usam pedras como ferramentas e guardam a favorita numa dobra de pele debaixo do braço.
prank-cucumber_guts-line = Zeus cutucou. Levou tripa na cara.
prank-cucumber_guts = Zeus cutucou o pepino-do-mar e levou as tripas dele na cara. Alguns pepinos-do-mar expelem os próprios órgãos para distrair um atacante e depois os regeneram. Peixes chamados peixes-pérola chegam a morar dentro do traseiro deles.
prank-krill_scales-line = Olimpo: 0. Krill: centenas de milhões de toneladas.
prank-krill_scales = Tritão pôs o Olimpo num prato da balança e um enxame de krill no outro. O Olimpo subiu. Todo o krill antártico junto pesa cerca de 500 milhões de toneladas, o que faz dele um dos animais mais abundantes do planeta.
prank-sperm_whale_click-line = CLIQUE.
prank-sperm_whale_click = Zeus trovejou. O cachalote respondeu com um único clique, e Zeus foi conferir se tinha ficado surdo. Os cliques do cachalote podem chegar a 236 decibéis debaixo d'água, o som mais alto feito por qualquer animal.
prank-hagfish_slime-line = As três cabeças, Cérbero.
prank-hagfish_slime = A feiticeira encheu Cérbero de gosma. As três cabeças. A gosma da feiticeira incha até 10 mil vezes o tamanho inicial em menos de meio segundo, e a feiticeira dá um nó no próprio corpo para se limpar.
prank-osedax_mail-line = Foi mal, comemos sua correspondência.
prank-osedax_mail = Os vermes-de-osso comeram a baleia de Hades antes que ele pudesse abri-la. Os vermes Osedax não têm boca nem intestino: enfiam raízes no osso e deixam bactérias dentro deles digerirem tudo.
prank-lanternfish_glow-line = Quem precisa do sol?
prank-lanternfish_glow = Ao anoitecer, os peixes-lanterna subiram e iluminaram o mar inteiro sem nenhuma ajuda de Hélio. Cerca de três em cada quatro animais do oceano aberto conseguem produzir a própria luz, e as camadas de peixes-lanterna e outros bichinhos são tão densas que os primeiros sonares as confundiram com um falso fundo.
prank-copepod_snub-line = Abaixa essa luz, Selene. Fui.
prank-copepod_snub = Selene surgiu cheia e brilhante para a sua grande noite, e os copépodes afundaram até sumir de vista, deixando-a brilhar sobre um mar vazio. No escuro inverno ártico, os copépodes e outros bichinhos marcam suas subidas e descidas pela lua, e quando ela está cheia o enxame inteiro desce uns 50 metros para se esconder dos peixes que caçam ao luar.
prank-leatherback_fans-line = Nhac. Seu fã-clube.
prank-leatherback_fans = A tartaruga-de-couro comeu o fã-clube de águas-vivas-da-lua de Selene, uma por uma. Tartarugas-de-couro vivem quase só de águas-vivas, e a garganta delas é forrada de espinhos voltados para trás para nada escapar.
prank-coral_party-line = Tá, essa É por você.
prank-coral_party = Os corais deram uma festa de desova sob a lua cheia, e dessa vez era mesmo por Selene. Muitos corais de recife liberam óvulos e espermatozoides nas mesmas poucas noites depois da lua cheia.
prank-kelp_wheat-line = Passei o seu trigo. Duas vezes.
prank-kelp_wheat = A alga-gigante cresceu além do trigo premiado de Deméter enquanto ela olhava. A alga-gigante pode crescer uns 60 cm em um único dia.
prank-tubeworm_farm-line = Sem sol. Sem boca. Ótima colheita.
prank-tubeworm_farm = O verme-tubo-gigante mostrou a fazenda dele para Deméter: sem sol, sem terra, nem mesmo boca. Esses vermes não têm intestino; bactérias dentro deles fazem comida com as substâncias químicas da fonte.
prank-yeti_dance-line = Valeu pelo calor, chefe.
prank-yeti_dance = O caranguejo-yeti dançou sobre o "vazamento da forja" de Hefesto, balançando as garras peludas para cultivar as bactérias que vivem nelas. Alguns caranguejos-yeti balançam mesmo os braços sobre as fontes para alimentar as bactérias que depois comem.
prank-pompeii_bath-line = Que banho gostoso.
prank-pompeii_bath = O verme-de-pompeia relaxou numa água que Hefesto acha quente demais para trabalhar. A cauda dele fica em água de até 50 °C enquanto a cabeça de plumas aparece numa água de uns 22 °C.
prank-shrimp_spark-line = Tá quente aqui ou sou eu?
prank-shrimp_spark = O camarão-pistola estalou a pinça para Hélio e fez um clarão próprio. O estalo dispara um jato tão rápido que forma uma bolha, e quando ela colapsa esquenta a uns 4.700 °C por um instante, perto da temperatura da superfície do sol.
prank-diatom_breath-line = Respira fundo. De nada.
prank-diatom_breath = Éolo se gabava de que todo fôlego da Terra é ar dele. As diatomáceas lembraram que produzem cerca de um quinto do oxigênio do planeta, dentro de carapaças de vidro que elas mesmas constroem.
prank-salp_jet-line = Quem precisa de vento?
prank-salp_jet = Éolo ofereceu uma carona às salpas nos ventos dele. Elas saíram a jato sem ele, bombeando água pelo corpo em forma de barril. As salpas se movem mesmo a jato, e se clonam em correntes tão depressa que um enxame se estende por quilômetros em poucas semanas.
prank-seal_count-line = 49, 50, 50, 49...
prank-seal_count = As focas-comuns trocavam de lugar toda vez que Proteu as contava, e ele perdeu a conta de novo. No mito, ele conta as focas todo meio-dia. Focas-comuns de verdade conseguem seguir um peixe sentindo com os bigodes os redemoinhos que ele deixa na água, mesmo de olhos vendados.
prank-elephant_dive-line = Volto em duas horas.
prank-elephant_dive = Um elefante-marinho mergulhou durante a contagem e ficou lá embaixo quase duas horas. Proteu o deu por perdido e depois o achou de novo. Elefantes-marinhos mergulham a mais de 1.500 metros e prendem a respiração por quase duas horas.
prank-pearlfish_home-line = Você não quer saber, sério.
prank-pearlfish_home = Proteu, que vira qualquer coisa, perguntou ao peixe-pérola onde ele mora. Ele mostrou: dentro de um pepino-do-mar, pela porta dos fundos. Algumas espécies de peixe-pérola até beliscam as entranhas do anfitrião lá de dentro.
prank-octopus_jar-line = Seis braços livres. Supera essa, coruja.
prank-octopus_jar = O polvo venceu a coruja de Atena num concurso de abrir potes e ainda sobraram seis braços. Cerca de dois terços dos neurônios de um polvo ficam nos braços, que conseguem sentir gosto e tatear sozinhos.
prank-squid_stare-line = Concurso de encarar? Bora.
prank-squid_stare = A coruja de Atena, famosa pelos olhos grandes, perdeu um concurso de encarar para a lula-gigante. Os olhos dela podem ter uns 27 cm de diâmetro, os maiores de qualquer animal junto com os da lula-colossal.
prank-dolphin_names-line = Oi, moça da coruja.
prank-dolphin_names = Os golfinhos se chamaram pelo nome a tarde toda e chamaram Atena de "a moça da coruja". Golfinhos-nariz-de-garrafa inventam o próprio assobio-assinatura e respondem quando outro golfinho o imita, quase como um nome.
prank-tuna_fins-line = Te vejo na chegada.
prank-tuna_fins = Hermes desafiou o atum-rabilho para uma corrida. Ele dobrou as nadadeiras em sulcos no corpo e o deixou para trás. O atum-rabilho guarda as nadadeiras para cortar o arrasto e mantém os músculos mais quentes que o mar ao redor.
prank-mako_speed-line = Revanche? Não, obrigado.
prank-mako_speed = O mako disse a Hermes que faz 70 km/h, e Hermes desistiu sem nem tentar. Quando os cientistas finalmente mediram um mako direto, a arrancada mais rápida foi de uns 18 km/h. Hermes quer revanche. O mako recusou.
prank-swordfish_eyes-line = Tô te vendo chegar.
prank-swordfish_eyes = Hermes tentou passar escondido pelo peixe-espada na água fria e escura. Ele viu Hermes sem esforço: o peixe-espada tem um órgão especial que aquece os olhos e o cérebro de 10 a 15 °C acima da água ao redor, para a visão acompanhar presas rápidas.
prank-parrotfish_sand-line = Sua praia? Eu que fiz.
prank-parrotfish_sand = Afrodite se esticou na sua praia branca. O peixe-papagaio explicou de onde veio a areia. Peixes-papagaio arrancam pedaços de rocha de coral, moem tudo e fazem cocô em forma de areia: um grande pode produzir centenas de quilos por ano.
prank-bunny_ears-line = São para cheirar.
prank-bunny_ears = O coelhinho-do-mar ganhou o concurso de beleza de Afrodite, contra Afrodite. As orelhas de coelho são rinóforos que cheiram a água, e o pelo fofinho é coberto de varetinhas minúsculas.
prank-orca_hat-line = Chama-se moda, pesquisa aí.
prank-orca_hat = A orca apareceu na festa de Afrodite usando um salmão morto como chapéu, e o grupo todo copiou. Em 1987 orcas de Puget Sound usaram salmões na cabeça por semanas, e em 2024 uma relançou a moda.
prank-humpback_charts-line = Número um em todos os oceanos.
prank-humpback_charts = A música nova de Apolo durou uma semana. A das jubartes ainda está tocando no oceano inteiro. Os cantos das jubartes passam de uma população para outra por bacias oceânicas inteiras, como um hit.
prank-sea_lion_beat-line = Tá fora do ritmo, Apolo.
prank-sea_lion_beat = O leão-marinho balançou a cabeça na lira de Apolo e marcou o ritmo melhor que o baterista dele. Uma leoa-marinha da Califórnia chamada Ronan aprendeu a balançar a cabeça no ritmo da música, até em músicas que nunca tinha ouvido.
prank-ice_worm_fire-line = Agora seu fogo é de gelo.
prank-ice_worm_fire = O verme-do-gelo mostrou a Hefesto a casa dele: gelo que pega fogo. Vermes-do-gelo cavam em hidrato de metano no fundo do mar, um gelo que prende tão bem o metano que dá para acendê-lo.
log-meddle-coming = { $god } está tramando vingança
feed-meddle-coming-zeus = Zeus cansou das suas criaturas. Está guardando um raio para a casa delas. Uma oferenda pode acalmá-lo.
feed-meddle-coming-hades = Hades está reclamando do barulho de novo e de olho na área dos brincalhões. Uma oferenda pode acalmá-lo.
feed-meddle-coming-helios = Hélio está guiando a carruagem bem baixo sobre a área dos brincalhões, de propósito. Uma oferenda pode acalmá-lo.
feed-meddle-coming-selene = Selene está puxando as marés com uma cara nada boa. Uma oferenda pode acalmá-la.
feed-meddle-coming-demeter = Deméter ficou muito quieta, e a água perto dos brincalhões está esfriando. Uma oferenda pode acalmá-la.
feed-meddle-coming-hephaestus = Hefesto está afiando o martelo e perguntando onde exatamente suas criaturas moram. Uma oferenda pode acalmá-lo.
feed-meddle-coming-aeolus = Éolo está amarrando o odre dos ventos sobre a casa dos brincalhões. Uma oferenda pode acalmá-lo.
feed-meddle-coming-proteus = Proteu parou de contar focas e começou a olhar para a lama da sua plataforma. Uma oferenda pode acalmá-lo.
feed-meddle-coming-athena = Atena está escrevendo uma aula enorme para as suas criaturas. Uma oferenda pode acalmá-la.
feed-meddle-coming-hermes = Hermes está dando voltas na casa dos brincalhões, cada vez mais rápido. Uma oferenda pode acalmá-lo.
feed-meddle-coming-aphrodite = Afrodite está passando pó no nariz sobre a casa dos brincalhões, irritada. Uma oferenda pode acalmá-la.
feed-meddle-coming-apollo = Apolo está afinando para um show bem em cima dos brincalhões, com os holofotes no máximo. Uma oferenda pode acalmá-lo.
log-meddle = { $god } se intrometeu
feed-meddle-zeus = Zeus lançou o raio no mar. Os raios quebram o nitrogênio do ar e a chuva o traz como nitrato: ele acabou de adubar o seu plâncton.
feed-meddle-hades = Hades arrastou os restos à deriva até o fundo. É só neve marinha com pressa: boa parte do fundo do mar profundo vive de restos que afundam lá de cima.
feed-meddle-helios = Hélio estacionou a carruagem bem baixo sobre os brincalhões, e a água da superfície fica mais quente por uma estação. Água quente guarda menos oxigênio, e ninguém gosta disso.
feed-meddle-selene = Selene puxou a maré com força. Marés fortes mexem a água e trazem nutrientes lá de baixo. Então, obrigado, Selene.
feed-meddle-demeter = Deméter entrou em luto e a água acima dos brincalhões esfriou por uma estação. Água fria guarda mais oxigênio, então os peixes não reclamam.
feed-meddle-hephaestus = Hefesto bateu o martelo no fundo do mar e o rachou. Depois de erupções submarinas reais surgem fontes novas, e vermes tubícolas chegam em um ou dois anos.
feed-meddle-aeolus = Éolo fechou o odre dos ventos sobre os brincalhões. Nada de tempestades por uma estação. Tempestades trazem nutrientes de baixo, então a água parada passa um pouco de fome.
feed-meddle-proteus = Proteu virou um deslizamento de lama e desceu o talude. É uma corrente de turbidez de verdade: leva lama e comida da plataforma até o fundo profundo, onde os necrófagos adoram.
feed-meddle-athena = Atena deu uma aula tão fria que a água sobre os brincalhões esfriou por uma estação. Água fria guarda mais oxigênio, então os peixes aprenderam alguma coisa.
feed-meddle-hermes = Hermes correu em volta dos brincalhões tão rápido que levantou vento. O vento empurra a água da superfície e a água funda sobe para ocupar o lugar, com nutrientes: ressurgência de graça.
feed-meddle-aphrodite = Afrodite passou pó no nariz sobre os brincalhões. A poeira do deserto de verdade voa até o mar e é rica em ferro, então o plâncton está radiante.
feed-meddle-apollo = Apolo aumentou os holofotes sobre os brincalhões, e a água da superfície está mais quente por uma estação. Água quente guarda menos oxigênio. O público foi embora.
log-offering = Oferenda a { $god } (-{ $glory })
feed-offering = Poseidon enviou a { $god } uma oferenda de { $glory } de Glória. Tudo perdoado. Por enquanto.
prophecy-meddle = { $god } está tramando vingança.
meddle-brewing = A vingança de { $god } está chegando
meddle-line-zeus = Toma ISSO! Peraí, isso é adubo?
meddle-line-hades = Pra baixo. Tudo.
meddle-line-helios = Calor demais? Ótimo.
meddle-line-selene = Fluxo e refluxo, querido. Mais fluxo.
meddle-line-demeter = Nada de colheita pra vocês.
meddle-line-hephaestus = QUEM MEXEU NA MINHA FORJA?
meddle-line-aeolus = Nem um sopro para vocês.
meddle-line-proteus = Agora sou um deslizamento.
meddle-line-athena = Prestem atenção. Isso cai na prova.
meddle-line-hermes = Me pega se for capaz.
meddle-line-aphrodite = Um pouquinho de pó não faz mal a ninguém.
meddle-line-apollo = Essa é para os brincalhões!
meddle-desc-zeus = Vingança: raios e tempestade na casa dos brincalhões. Raios produzem nitrato, então o tiro pode sair pela culatra.
meddle-desc-hades = Vingança: arrasta os restos à deriva até o fundo. Os carniceiros lá embaixo não vão se importar.
meddle-desc-helios = Vingança: aquece a água da superfície sobre os brincalhões por uma estação.
meddle-desc-selene = Vingança: uma maré de sizígia que revolve a água. Água revolvida traz nutrientes.
meddle-desc-demeter = Vingança: esfria a água da superfície sobre os brincalhões por uma estação.
meddle-desc-hephaestus = Vingança: uma martelada que levanta o fundo do mar. Algo pode se abrir.
meddle-desc-aeolus = Vingança: nada de tempestades sobre a casa dos brincalhões por uma estação. Água parada traz menos nutrientes.
meddle-desc-proteus = Vingança: a lama desliza talude abaixo. O fundo profundo faz um banquete.
meddle-desc-athena = Vingança: esfria a água da superfície sobre os brincalhões por uma estação.
meddle-desc-hermes = Vingança: um redemoinho de vento sobre os brincalhões. O vento traz água funda, então pode sair pela culatra.
meddle-desc-aphrodite = Vingança: uma nuvem de poeira sobre os brincalhões. A poeira traz ferro, então pode sair pela culatra.
meddle-desc-apollo = Vingança: holofotes que esquentam a água da superfície sobre os brincalhões por uma estação.
olympus-calm = { $god } está calmo. Sem rancor, sem planos.
olympus-grudge = { $god } guarda rancor: { $pct }%. Em 100% vem a vingança.
olympus-plotting = { $god } está tramando vingança!
olympus-offer = Oferecer { $glory } de Glória
olympus-offer-short = Precisa de { $glory } de Glória
goal-first_prank-title = Psiu
goal-first_prank-text = Dê o sinal verde para uma criatura tramando uma pegadinha com um deus visitante.
goal-first_prank-done = Sua primeira pegadinha no Olimpo. Zeus diz que já esperava. Não esperava.
goal-peace_offering-title = Oferenda de paz
goal-peace_offering-text = Acalme um deus irritado com uma oferenda de Glória.
goal-peace_offering-done = A oferenda foi aceita. O deus está calmo, as criaturas estão entediadas e Anfitrite diz que isso se chama diplomacia.
goal-prank_war-title = Guerra de pegadinhas
goal-prank_war-text = Faça oito pegadinhas com os deuses em uma partida.
goal-prank_war-done = Oito pegadinhas. O Olimpo agora olha embaixo das carruagens antes de subir.
ach-first_prank-title = Psiu
ach-first_prank-text = Dê o sinal verde para uma criatura fazer uma pegadinha com um deus.
ach-pranks_ten-title = Reincidentes
ach-pranks_ten-text = Faça dez pegadinhas diferentes, somando todas as partidas.
ach-pranks_all-title = O Livro de pegadinhas completo
ach-pranks_all-text = Faça todas as pegadinhas do Livro de pegadinhas.
ach-prank_every_god-title = Ninguém está a salvo
ach-prank_every_god-text = Faça uma pegadinha com cada deus possível, somando todas as partidas.
ach-meddled-title = Troco
ach-meddled-text = Deixe o rancor de um deus transbordar numa intromissão.
ach-offering-title = Oferenda de paz
ach-offering-text = Acalme um deus irritado com uma oferenda.
## Accessibility
settings-tab-access = Acessibilidade
access-palette = Cores
access-palette-standard = Padrão
access-palette-safe = Para daltonismo
access-captions = Legendas de sons
access-reduce-motion = Reduzir movimento
access-high-contrast = Interface de alto contraste
access-note = A paleta para daltonismo muda as camadas do mapa, as cores dos eventos do registro e os estados das espécies. Reduzir movimento leva a câmera aos momentos importantes na hora, sem deslizar. O tamanho da interface fica na página Tela.
caption-arrived = Toque de concha: chega uma espécie nova
caption-settled = Sino claro: uma espécie se estabelece
caption-left = Notas descendo: uma espécie vai embora
caption-goal = Fanfarra do Olimpo
caption-rumble = O fundo do mar ressoa
caption-swirl = A água rodopia
caption-sparkle = Um brilho cintilante
caption-call-humpback = Canto de baleia-jubarte, ao longe
caption-call-minke = O "boing" de uma baleia-minke, ao longe
caption-call-gray = Chamados de baleia-cinzenta, ao longe
caption-call-blue = O gemido grave de uma baleia-azul
caption-call-bowhead = Os chamados que sobem e descem de uma baleia-da-groenlândia
caption-call-toadfish = Um peixe-sapo zumbe
caption-call-grouper = Uma garoupa ressoa
caption-call-other = Um chamado distante
caption-life-crackle = O fundo começa a estalar com camarões e caranguejos
caption-life-fish = Os peixes começam a grunhir e tamborilar
caption-life-vent = O campo de fontes borbulha
caption-life-school = Cardumes passam zunindo
caption-life-otter = Uma lontra-marinha quebra uma concha
caption-life-seal = As focas latem
caption-life-dolphin = Os golfinhos assobiam
caption-life-sperm = Cliques de cachalote
caption-life-orca = As orcas chamam
caption-life-beluga = As belugas assobiam e chilreiam
caption-music-calm = Toca uma música tranquila
caption-music-trouble = Música inquieta: algo está errado
# Crash reports and play statistics
settings-tab-privacy = Privacidade
settings-tab-mods = Mods
consent-title = Quer ajudar a melhorar o Sea Keeper?
consent-intro = Se quiser, o jogo pode enviar um relatório quando travar, e alguns dados anônimos sobre suas partidas, como quanto tempo cada nível leva para chegar. Nunca seu nome, seus arquivos ou qualquer coisa que você digite.
consent-crash = Enviar relatórios de erro
consent-crash-desc = O que deu errado, a versão do jogo, seu sistema e sua placa de vídeo. Ajuda a corrigir travamentos em máquinas que não consigo testar.
consent-analytics = Compartilhar estatísticas anônimas
consent-analytics-desc = Qual início você escolhe, quando cada nível chega, quais poderes você usa e onde você para. Com um id aleatório, sem ligação com você.
consent-yes = Sim
consent-no = Não
consent-note = Seja qual for sua escolha, um registro de erros sempre fica salvo neste computador para relatar bugs. Você pode mudar isso quando quiser em Configurações, na aba Privacidade.
consent-no-thanks = Não, obrigado
consent-continue = Continuar
privacy-intro = Nada é enviado a menos que você ative aqui.
privacy-crash = Enviar relatórios de erro
privacy-crash-desc = Quando o jogo trava: o que deu errado, a versão do jogo, seu sistema e sua placa de vídeo. Uma cópia sempre fica salva neste computador.
privacy-analytics = Compartilhar estatísticas anônimas
privacy-analytics-desc = Qual início você escolhe, quando cada nível chega, quais poderes você usa e onde você para de jogar. Enviado com um id aleatório, nunca seu nome ou arquivos.
privacy-not-set-up = Indisponível nesta cópia do jogo
privacy-open-folder = Abrir pasta de registros de erro
privacy-reset-id = Criar um novo id aleatório
privacy-crash-where = Os registros de erro ficam salvos em:
crash-notice = O Sea Keeper fechou inesperadamente da última vez. Um registro do erro foi salvo em { $path }. Anexe-o a um relato de bug, por favor.
## Updates: Settings > General, and the card on the title screen
settings-general-updates = Procurar atualizações
update-version = Versão { $version }
update-check-now = Procurar agora
update-status-off = A busca por atualizações está desligada.
update-status-store = As atualizações vêm da loja onde você instalou o jogo.
update-status-checking = Procurando atualizações…
update-status-latest = Você tem a versão mais recente.
update-status-available = A versão { $version } saiu.
update-status-downloading = Baixando a versão { $version }…
update-status-ready = A versão { $version } foi baixada.
update-status-installing = Instalando a versão { $version }…
update-status-failed = Não foi possível procurar atualizações.
update-available-title = Sea Keeper { $version } saiu
update-available-body = Você tem a { $current }. Baixar agora? Nada é instalado até você mandar.
update-available-manual = Você tem a { $current }. Pegue a nova versão na página de downloads.
update-download = Baixar
update-whats-new = Novidades
update-later = Depois
update-skip = Pular esta versão
update-download-page = Página de downloads
update-downloading-title = Baixando Sea Keeper { $version }
update-progress = { $done } de { $total } MB
update-cancel = Cancelar
update-ready-title = Sea Keeper { $version } está pronto
update-ready-body = O download foi conferido. O Sea Keeper vai fechar, instalar a atualização e abrir de novo.
update-note-windows = O Windows vai pedir permissão para fazer alterações.
update-note-linux = O sistema vai pedir sua senha.
update-install = Instalar e reiniciar
update-installing-title = Instalando Sea Keeper { $version }…
update-installing-body = Siga as instruções do sistema.
update-manual-title = Falta um passo
update-manual-dmg = Abra a imagem de disco e arraste o Sea Keeper para Aplicativos, substituindo a versão antiga. Depois abra de novo.
update-manual-command = Para terminar, rode isto em um terminal e abra o Sea Keeper de novo:
update-open-dmg = Abrir imagem de disco
update-open-folder = Abrir pasta
update-failed-title = A atualização não funcionou
update-failed-network = Não foi possível acessar o GitHub. Verifique sua conexão e tente de novo.
update-failed-data = As informações da atualização pareciam erradas, então nada foi baixado.
update-failed-checksum = O download não bateu com a soma de verificação, então foi descartado.
update-failed-disk = Não foi possível salvar o download: { $detail }
update-failed-install = Não foi possível instalar a atualização: { $detail }
update-try-again = Tentar de novo
update-close = Fechar


# Power bar switching to tiles once the cards no longer fit on one row
powerbar-tiles-title = A barra de poderes agora é compacta
powerbar-tiles-text = Seus poderes não cabem mais como cartas, então cada um virou um bloco. Deixe o cursor sobre um bloco ou toque e segure para ver o nome, o custo e a tecla.

# Estatísticas e história do mundo
stats-open = Estatísticas e história
stats-title = História do mundo
stats-years = anos registrados
stats-living = espécies vivas agora
stats-ever = espécies já estabelecidas
stats-peak = máximo de espécies ao mesmo tempo
stats-earned = Glória ganha
stats-population = População
stats-glory = Glória
stats-empty = Jogue uma ou duas estações e os gráficos se preenchem.
stats-all-tiers = Todos os níveis
stats-by-tier-note = Biomassa total de cada nível, uma vez por estação. A escala é logarítmica: cada linha da grade vale dez vezes a de baixo.
stats-species-note = Biomassa das espécies deste nível, uma vez por estação (escala logarítmica). A linha começa quando a espécie chega e se interrompe onde ela sumiu.
stats-species-note-count = Quantos indivíduos cada espécie deste nível tem, uma vez por estação (escala logarítmica). A linha começa quando a espécie chega e se interrompe onde ela sumiu.
stats-glory-held = Glória disponível
stats-glory-rate = Glória ganha por estação
stats-other = Outras ({ $count })
stats-year = Ano { $year }
stats-year-long = Ano { $year }
stats-nothing-yet = Nada vive aqui ainda
stats-timeline = Linha do tempo
stats-began = O mundo nasceu: { $start }
stats-records-begin = Começam os registros (este mundo é mais antigo que sua história)
stats-returned = { $species } voltaram
stats-challenge = Desafio concluído
stats-endgame = O Olimpo se rende

# Credits and about
credits-open = Créditos e sobre · v{ $version }
credits-title = Créditos e sobre
credits-version = Versão { $version }
credits-created-by = Criado por
credits-license = Sea Keeper é software livre e de código aberto sob a licença MIT. Você pode usar, copiar, modificar e compartilhar.
credits-made-with = Feito com Rust e o motor de jogos Bevy.
credits-sounds = Sons
credits-sounds-body = Os cantos de baleia, os coros de peixes, os camarões-pistola e os latidos de focas são gravações reais dos hidrofones SanctSound da NOAA nos Santuários Marinhos Nacionais dos EUA, em domínio público. Todos os outros sons são sintetizados a partir de modelos de instrumentos da Grécia antiga.
credits-fonts = Fontes
credits-fonts-body = O texto usa as fontes Noto do Google, sob a SIL Open Font License.
credits-science = Ciência
credits-science-body = O som das bolhas segue um modelo físico de como elas vibram ao se formar.
credits-thanks = Obrigado
credits-thanks-body = A todos que gravam, estudam e protegem o oceano real, e a você por cuidar deste.
credits-software = Software de código aberto
credits-software-body = { $count ->
    [one] Sea Keeper é construído sobre 1 crate Rust de código aberto. Obrigado a quem o criou.
   *[other] Sea Keeper é construído sobre { $count } crates Rust de código aberto. Obrigado a quem os criou.
}
credits-licenses-file = O texto completo de cada licença está em { $file }, junto ao jogo.

## Daily and shared seas (challenge worlds): the daily sea and sea codes.
menu-challenges = Mar do dia e mares compartilhados
menu-challenges-sub = O mar de hoje, ou o código de mar de um amigo
challenge-intro = Todo mar tem um código. Jogue o mar de hoje, igual para todos, ou digite um código que um amigo te mandou. Esses mares começam sem louros, e sua pontuação é a Glória que você ganha nos primeiros { $years } anos.
challenge-daily-title = O mar de hoje · { $date }
challenge-sea-line = Mapa { $size } · código { $code }
challenge-daily-rules = Todo mundo que joga hoje começa aqui. Um mar novo surge todo dia à meia-noite UTC. Compare sua Glória depois de { $years } anos com a dos seus amigos.
challenge-daily-mods = Seus mods mudam o mar de hoje, então ele não será igual ao de quem joga sem eles.
challenge-best-today = Seu melhor de hoje: { $glory } de Glória
challenge-play-daily = Jogar o mar de hoje
challenge-continue-daily = Continuar
challenge-code-title = Jogar um código de mar
challenge-code-text = Ganhou um código de um amigo? Digite ou cole para começar exatamente o mesmo mar.
challenge-play-code = Jogar este mar
challenge-share-hint = Para compartilhar um mar, copie o código em Mundos e jogos salvos, ou no menu do jogo (Esc).
challenge-played = Seus mares do dia e compartilhados
code-paste = Colar
code-placeholder = XXXX-XXXX-XXXX
code-empty = Digite ou cole um código com 12 letras e dígitos (16 para um mar feito com mods).
code-ok = { $start } · mapa { $size }
code-error-length = Um código de mar tem 12 letras e dígitos, ou 16 para um mar feito com mods.
code-error-character = Um código de mar só usa letras e dígitos.
code-error-typo = Este código tem um erro de digitação. Confira com o do seu amigo.
code-error-newer = Este código vem de uma versão mais nova do Sea Keeper. Atualize para jogá-lo.
code-error-invalid = Isto não é um código de mar.
code-mods-code-has-none = Este mar foi feito sem mods. Seus mods mudam o jogo, então seu mar será diferente. Desative-os em Configurações, Mods para ficar igual.
code-mods-none-loaded = Este mar foi feito com mods que você não tem ativados, então seu mar será diferente. Pergunte ao seu amigo quais mods ele usa.
code-mods-different = Este mar foi feito com outros mods (ou outras versões deles), então seu mar será diferente. Pergunte ao seu amigo quais mods ele usa.
sea-code = Código do mar
code-copy = Copiar
code-copied = Copiado
challenge-score = Pontuação: { $glory } de Glória em { $years } anos
challenge-year-progress = Ano { $year } de { $years } · { $glory } de Glória até agora
challenge-unscored = Ainda sem pontuação ({ $years } anos)
challenge-daily-chip = Mar do dia { $date }
challenge-code-chip = Código de mar
challenge-daily-name = Mar do dia { $date }
challenge-code-name = Mar { $code }
challenge-done-title = Mar pontuado
challenge-done = { $glory } de Glória em { $years } anos. Compartilhe o código { $code } e veja quem se sai melhor.
log-challenge-daily = O mar de hoje: igual para todos, sem louros. Sua pontuação é a Glória ganha em { $years } anos. Código: { $code }
log-challenge-code = Um mar compartilhado, sem louros. Sua pontuação é a Glória ganha em { $years } anos. Código: { $code }

## Mods page (settings)
mods-intro = Mods adicionam espécies, desafios e traduções, ou mudam os sons e os números do jogo. Coloque cada mod na própria pasta dentro da pasta de mods. Os mods carregam de cima para baixo, então o de baixo vence quando dois mudam a mesma coisa.
mods-none = Nenhum mod ainda. Coloque a pasta de um mod na pasta de mods e reinicie o jogo.
mods-loaded = Carregado
mods-off = Desligado
mods-failed = Não carregou
mods-on-next = Liga ao reiniciar
mods-off-next = Desliga ao reiniciar
mods-restart = Mudanças nos mods valem na próxima vez que você abrir o Sea Keeper.
mods-open-folder = Abrir pasta de mods
mods-where = Pasta de mods:
mods-list-none = nenhum mod

## A lição de Tritão: o mar de treino guiado
menu-tutorial = Aprenda com Tritão
menu-tutorial-sub = Um mar de treino curto e guiado para a primeira vez
lesson-opening = Aqui é Tritão, Poseidon. Este é um mar de treino em mar aberto. Nada aqui é salvo, então pode bagunçar à vontade.
lesson-step = Lição de Tritão, { $n } de { $total }
lesson-waiting = Tritão espera você experimentar.
lesson-skip-step = Pular esta etapa
lesson-leave = Sair da lição
lesson-new-sea = Começar meu próprio mar
lesson-stay = Ficar mais um pouco
lesson-welcome-title = Um mar de treino
lesson-welcome = Neste pedaço de mar aberto só vivem diatomáceas e outras algas à deriva, que produzem alimento com a luz do sol. Sua tarefa é construir uma cadeia alimentar sobre elas, de pequenos herbívoros até baleias. Você não pode colocar um único animal: você molda a água, e a vida decide se vem.
lesson-look-title = Olhe em volta
lesson-look = Segure o botão direito do mouse e arraste para girar a vista, e use a roda para aproximar. { $pan } movem a vista e { $turn } a giram. Experimente agora.
lesson-look-pad = Mova o analógico direito para deslocar a vista e aperte os gatilhos para aproximar. O analógico esquerdo move o cursor. Experimente agora.
lesson-chain-title = A cadeia alimentar
lesson-chain = Abra o Códice no alto da tela (ele brilha). Ele lista cada espécie por nível: algas embaixo, depois os herbívoros que as comem, peixes pequenos, caçadores e, no topo, as grandes baleias. Cada nível vive do nível de baixo.
lesson-species-title = Quem come o quê
lesson-species = Escolha qualquer espécie no Códice. O verde marca o que ela come e o vermelho o que a come, e o painel lateral diz quanta comida ela encontra e quanto falta para ela vir. Herbívoros como os copépodes precisam de algas de sobra. Feche o Códice quando terminar.
lesson-seed-title = Alimente as algas
lesson-seed = Aqui as algas têm pouco ferro. Escolha Semear as águas na barra de poderes (ela brilha) e clique no mar perto das algas. Ela solta poeira rica em ferro, como as tempestades do deserto fazem de verdade. Cada poder custa Glória, mostrada no alto.
lesson-seed-pad = Aqui as algas têm pouco ferro. Aperte { $prev } ou { $next } para escolher Semear as águas (ela brilha), aponte para o mar perto das algas e aperte A. Ela solta poeira rica em ferro, como as tempestades do deserto fazem de verdade. Cada poder custa Glória, mostrada no alto.
lesson-speed-title = Deixe o tempo correr
lesson-speed = Até agora o tempo ficou parado. A vida anda em estações. Acelere o tempo para 3x ou mais com os botões no canto superior direito (eles brilham). Você pode pausar quando quiser.
lesson-newcomers-title = Espere os recém-chegados
lesson-newcomers = Quando as algas têm comida de sobra, os herbívoros percebem e enviam fundadores, mas só para águas que você trabalhou há pouco. A área que você semeou brilha em dourado por um ano. Deixe o tempo correr e observe o diário de Tritão à esquerda. Num mar de verdade isso leva algumas estações; aqui eu apressei.
lesson-settle-title = Ajude a se estabelecer
lesson-settle = Os fundadores ainda não se estabeleceram. Eles precisam manter o número acima de um mínimo por algumas estações. Continue alimentando as algas embaixo deles: Agitar correntes (ela brilha) traz água rica do fundo. Se sumirem, outros tentam de novo mais tarde.
lesson-glory-title = Glória e desafios
lesson-glory = Cada espécie estabelecida rende Glória a cada estação, e uma espécie próspera rende mais. Gaste em poderes. Os desafios do Olimpo, no canto superior esquerdo, dão recompensas, e novos poderes se abrem conforme sua cadeia alimentar cresce.
lesson-done-title = Fim da lição
lesson-done = Você já sabe o básico: moldar a água, deixar o tempo correr e ajudar os recém-chegados a se estabelecer. Comece seu próprio mar quando quiser, ou fique jogando aqui. Este mar de treino não é salvo.
## Polar seas and the deep water column

start-polar = Mares polares
tab-polar = Polar
branch-polar = mares polares
branch-blurb-polar = O extremo norte congelado. Algas crescem embaixo do gelo marinho, e tudo espera a primavera.
branch-energy-polar = luz do sol através do gelo
opening-polar = Tritão: Senhor, o mar está vazio e o Olimpo está rindo. Lá no norte a água está congelando e o sol de inverno mal nasce, mas já tem alga crescendo embaixo do gelo. Agasalhe-se.
guide-welcome-polar = Seu mar começa no extremo norte, onde algas crescem embaixo do gelo marinho. Todo o resto precisa ser atraído, e você não manda em um peixe sequer. Você molda a água; a vida decide.
species-ice_algae = Algas do gelo
species-ice_algae-fact = A diatomácea Melosira arctica pende em fios embaixo do gelo marinho, alguns com vários metros. Quando o gelo derrete, os tufos afundam depressa e alimentam o fundo do mar, milhares de metros abaixo.
species-phaeocystis = Phaeocystis
species-phaeocystis-fact = As células de Phaeocystis podem viver sozinhas ou se juntar aos milhares em bolas de geleia grandes o bastante para serem vistas. Suas florações ajudam a dar ao mar o seu cheiro, que as aves marinhas seguem para achar comida.
species-arctic_copepod = Copépode ártico
species-arctic_copepod-fact = Os copépodes Calanus do Ártico se empanturram na floração da primavera e a guardam como óleo, que pode passar da metade do seu peso seco. Depois afundam centenas de metros, às vezes mais de um quilômetro, e dormem o inverno todo.
species-ice_amphipod = Anfípode do gelo
species-ice_amphipod-fact = Gammarus wilkitzkii passa a vida inteira agarrado à face de baixo do gelo marinho, pastando as algas dali. Não vive em nenhum outro lugar da Terra, então vai aonde o gelo for.
species-arctic_clam = Amêijoa truncada
species-arctic_clam-fact = Mya truncata vive enterrada na lama do Ártico e suga comida da água por um sifão que estica até quatro vezes o comprimento da concha. Amêijoas como ela são a refeição favorita da morsa.
species-arctic_cod = Bacalhau-do-ártico
species-arctic_cod-fact = O bacalhau-do-ártico vive mais ao norte que qualquer outro peixe, além de 84° N. Proteínas anticongelantes no sangue impedem que cristais de gelo cresçam, e os jovens se escondem em rachaduras do gelo. Focas, belugas, narvais e aves marinhas dependem dele.
species-ringed_seal = Foca-anelada
species-ringed_seal-fact = As focas-aneladas mantêm os buracos de respiração abertos o inverno todo raspando o gelo com suas garras fortes. As mães cavam tocas na neve sobre o gelo, em cima de um buraco, e os filhotes nascem lá dentro.
species-beluga = Beluga
species-beluga-fact = As belugas são chamadas de canários do mar por seus assobios, guinchos, chilreios e cliques. Ao contrário da maioria das baleias, as vértebras do pescoço não são fundidas, então elas conseguem acenar e virar a cabeça.
species-narwhal = Narval
species-narwhal-fact = A presa do narval é um dente: quase sempre o esquerdo, que nos machos sai em espiral pelo lábio superior e chega a uns 3 metros. Os narvais mergulham a uns 1.200 metros para pegar bacalhaus e alabotes.
species-walrus = Morsa
species-walrus-fact = As morsas acham as amêijoas na lama com seus bigodes sensíveis e depois sugam a parte mole da concha sem mastigar. Um adulto pode comer de 3.000 a 6.000 amêijoas em uma refeição.
species-bowhead_whale = Baleia-da-groenlândia
species-bowhead_whale-fact = A baleia-da-groenlândia pode viver mais de 200 anos. Caçadores no Alasca já acharam pontas de arpão de pedra e de ferro do século XIX dentro de baleias vivas, e elas abrem buracos no gelo com o crânio pesado.
species-polar_bear = Urso-polar
species-polar_bear-fact = Oficialmente, o urso-polar é um mamífero marinho: passa quase a vida toda sobre o gelo marinho e caça principalmente focas-aneladas. No Alto Ártico canadense, um urso mata em média umas 43 focas-aneladas por ano, muitas delas filhotes.
species-greenland_shark = Tubarão-da-groenlândia
species-greenland_shark-fact = O radiocarbono do cristalino indica que o tubarão-da-groenlândia vive pelo menos 272 anos e talvez mais de 500, mais que qualquer outro vertebrado. Cresce cerca de um centímetro por ano e só amadurece por volta dos 150.
species-bristlemouth = Peixe-boca-de-cerdas
species-bristlemouth-fact = Os peixes-boca-de-cerdas, do tamanho de um dedo e com dentes que parecem agulhas, talvez sejam os vertebrados mais numerosos da Terra, mais que todas as aves e mamíferos juntos. Quase ninguém já ouviu falar deles.
species-vampire_squid = Lula-vampira
species-vampire_squid-fact = Apesar do nome, a lula-vampira come neve marinha: plâncton morto, cocô e outras migalhas que caem lá de cima. Ela pesca com um filamento grudento de até oito vezes o tamanho do corpo, enrola o que pegou em muco e come a bolinha.
species-anglerfish = Peixe-pescador-abissal
species-anglerfish-fact = As fêmeas do peixe-pescador balançam uma isca luminosa acesa por bactérias. Em algumas espécies, os machos minúsculos mordem uma fêmea e se fundem a ela para sempre, dividindo o sangue, e escapam da rejeição porque essas espécies abriram mão de parte do sistema imunológico.
species-stoplight_loosejaw = Peixe-dragão-de-luz-vermelha
species-stoplight_loosejaw-fact = Esse peixe-dragão acende um holofote vermelho que quase nada nas profundezas consegue ver, e ele mesmo enxerga o vermelho graças a um pigmento que tira, curiosamente, da clorofila dos copépodes que come. A mandíbula não tem fundo, então fecha muito rápido.
goal-ice_amphipods-title = Pastadores de cabeça para baixo
goal-ice_amphipods-text = Estabeleça anfípodes do gelo.
goal-ice_amphipods-done = Os anfípodes do gelo passam a vida inteira agarrados à face de baixo do gelo marinho e não vivem em mais lugar nenhum. O mundo deles é de cabeça para baixo, e eles parecem nem ligar.
goal-polar_four-title = Jardim sob o gelo
goal-polar_four-text = Tenha quatro espécies dos mares polares estabelecidas.
goal-polar_four-done = Quatro espécies sob o gelo. No Alto Ártico, as algas que crescem embaixo do gelo marinho podem ser a maior parte da comida, e começam a crescer quando o sol mal voltou.
goal-arctic_cod-title = Anticongelante
goal-arctic_cod-text = Estabeleça bacalhaus-do-ártico.
goal-arctic_cod-done = Bacalhau-do-ártico! O sangue deles leva proteínas anticongelantes, e quase toda foca, baleia e ave marinha daqui depende deles. Hades pergunta se funciona no Estige.
endgame-ice_crown-title = Coroa de gelo
endgame-ice_crown-text = Estabeleça baleias-da-groenlândia e ursos-polares, e narvais ou belugas, nos mares polares.
endgame-ice_crown-done = O Olimpo entrega o gelo. As baleias-da-groenlândia podem viver mais de 200 anos, e já tiraram pontas de arpão do século XIX de baleias vivas. Zeus de repente ficou muito interessado na dieta delas. (Copépodes.)
ach-polar_tier_3-title = Gelo fino
ach-polar_tier_3-text = Alcance o nível 3 em um jogo iniciado nos mares polares.
ach-endgame_ice_crown-title = Senhor do gelo
ach-endgame_ice_crown-text = Vença o final Coroa de gelo.
ach-narwhal-title = Unicórnio do mar
ach-narwhal-text = Estabeleça narvais.

# The Olympus Gazette: Olympus's yearly newspaper about your sea
gz-open = Gazeta do Olimpo
settings-gazette = Oferecer a Gazeta do Olimpo a cada ano novo
stats-prank = { $species } pregou uma peça em { $god }
stats-offering = Oferenda a { $god }
gz-masthead = A Gazeta do Olimpo
gz-motto = Todas as notícias que caem do céu. Fundada antes do tempo.
gz-edition = Edição do ano { $year }
gz-price = Um óbolo
gz-extra = Extra! Extra!
gz-notice = Saiu a Gazeta do Olimpo do ano { $year }. O Olimpo tem opiniões sobre o seu mar.
gz-read = Ler
gz-later = Depois
gz-older = Anterior
gz-newer = Próxima
gz-empty = Ainda não há edições. A primeira Gazeta sai quando o ano 1 terminar.
gz-byline-1 = Por Hermes, nosso repórter mais rápido
gz-byline-2 = Por Atena, que já previa isso
gz-byline-3 = Por Apolo, que também fez uma música sobre isso
gz-grudges = Boletim de rancores
gz-grudges-none = Nenhum deus levou uma peça este ano. O Olimpo acha isso suspeito.
gz-grudge-pranked = { $count ->
        [one] uma peça
       *[other] { $count } peças
    }
gz-grudge-meddled = { $count ->
        [one] se vingou uma vez
       *[other] se vingou { $count } vezes
    }
gz-grudge-paid = { $count ->
        [one] acalmado com uma oferenda
       *[other] acalmado com { $count } oferendas
    }
gz-quote = A frase do ano
gz-quote-line = “{ $line }”
gz-quote-by = { $species }, para { $god }
gz-census = Chegadas e partidas
gz-census-none = Ninguém chegou. Ninguém saiu. O Olimpo está entediado.
gz-moved-in = Chegaram: { $list }
gz-died-out = Sumiram: { $list }
gz-weather = Tempo
gz-weather-mild = Ameno o ano todo. Zeus diz que estava ocupado.
gz-weather-heat = { $count ->
        [one] Uma onda de calor. Hélio diz que nem passou perto.
       *[other] { $count } ondas de calor. Hélio diz que não passou perto de nenhuma.
    }
gz-markets = Mercado
gz-markets-line = A Glória subiu { $glory } no ano. Ambrosia estável. Néctar meio grudento.
gz-classifieds = Classificados
gz-ad-1 = PERDIDO: um raio. Visto pela última vez debaixo de uma lontra-marinha. Recompensa. Falar com Z.
gz-ad-2 = VENDE-SE: carruagem do sol, único dono, algumas queimaduras. Falar com H., no céu.
gz-ad-3 = PROCURAM-SE vizinhos tranquilos. Sem baleias, sem camarões, sem pepinos-do-mar. Tratar no monte Olimpo.
gz-ad-4 = DOA-SE: odre de ventos, quase vazio. Não abra. NÃO abra. Éolo.
gz-ad-5 = AULAS DE LIRA com o próprio deus da música. Criaturas marinhas, nem tentem. Apolo.
gz-ad-6 = PRECISA-SE de mensageiro. Tem que ser mais rápido que um atum. Sandálias por nossa conta. Falar com H.
gz-ad-7 = DESAPARECIDAS: várias focas. Atendem por “Proteu, pare de contar”.
gz-ad-8 = PROCURA-SE babá de coruja para o fim de semana. A coruja é mais sábia que você. Pagamento em azeitonas. Falar com A.
gz-ad-9 = AVISO de Hades: o submundo não é achados e perdidos. Parem de mandar baleias.
gz-endgame-1-head = O Olimpo se rende
gz-endgame-1-body = Depois de uma reunião de onze minutos, os deuses admitiram que o mar de Poseidon conseguiu: { $title }. Zeus chamou de “sorte” e saiu mais cedo.
gz-tier-1-head = O mar cria dentes
gz-tier-1-body = Os primeiros animais do nível { $tier } se estabeleceram no mar de Poseidon. O Olimpo disse que isso nunca aconteceria, e mantém o que disse.
gz-tier-2-head = A cadeia alimentar cresce de novo
gz-tier-2-body = O nível { $tier } chegou. Deméter quer saber quem alimenta tantas bocas. Poseidon responde: “uns aos outros”.
gz-began-1-head = Novo mar abre as portas
gz-began-1-body = Poseidon começou um mar novo: { $start }. O Olimpo dá um ano. Nosso crítico dá seis meses.
gz-settled-1-head = { $species } chega e não quer ir embora
gz-settled-1-body = O recém-chegado se estabeleceu de vez. O Olimpo já fez uma reclamação de barulho, só por garantia.
gz-settled-2-head = Novidade no bairro: { $species }
gz-settled-2-body = Poseidon chama de “um triunfo”. Zeus chama de “um peixe”. Nenhum dos dois quis responder perguntas.
gz-settled-3-head = O mar fica mais movimentado
gz-settled-3-body = { $species } se estabeleceu no mar de Poseidon. Nosso repórter pediu um comentário. Não houve nenhum.
gz-died-1-head = Obituário: { $species }
gz-died-1-body = Sumiu do mar de Poseidon. Deixa seus predadores, que agora passam fome. O Olimpo mandou flores. Afundaram.
gz-died-2-head = Adeus, { $species }
gz-died-2-body = O último se foi. Hades informa uma nova chegada lá embaixo e diz que a papelada é um pesadelo.
gz-collapsed-1-head = Despenca: { $species }
gz-collapsed-1-body = Os analistas do Olimpo culpam Poseidon. Poseidon culpa os analistas.
gz-collapsed-2-head = Tempos difíceis: { $species }
gz-collapsed-2-body = Restam poucos demais para seguir em frente. O Olimpo manda lembranças, e só.
gz-returned-1-head = Voltou: { $species }
gz-returned-1-body = Saiu batendo a porta. Agora voltou como se nada tivesse acontecido. Clássico.
gz-whalefall-1-head = Baleia cai; Hades adora
gz-whalefall-1-body = Uma baleia afundou até o leito do mar, e uma cidade inteira de vermes, caranguejos e peixes-bruxa se mudou para comê-la. Hades chamou de “uma surpresa adorável”.
gz-pranked-1-head = { $god } “nem liga” para as peças do mar
gz-pranked-1-body = { $count ->
        [one] Depois de uma peça este ano, { $god } disse aos repórteres que foi “muito engraçado” e que “está resolvendo”.
       *[other] Depois de { $count } peças este ano, { $god } disse aos repórteres que foi “muito engraçado” e que “está resolvendo”.
    }
gz-pranked-2-head = Mais uma peça em { $god }
gz-pranked-2-body = { $count ->
        [one] Uma peça este ano, e contando.
       *[other] { $count } peças este ano, e contando.
    } O Olimpo pediu a Poseidon que ponha uma coleira nas suas criaturas. Poseidon perguntou o que é uma coleira.
gz-pranked-3-head = O Olimpo exige respostas
gz-pranked-3-body = { $count ->
        [one] Quem pregou uma peça em { $god }? As criaturas do mar negam tudo, rindo baixinho.
       *[other] Quem não para de pregar peças em { $god }? { $count } vezes este ano! As criaturas do mar negam tudo, rindo baixinho.
    }
gz-meddled-1-head = { $god } contra-ataca
gz-meddled-1-body = Houve vingança. Nossa editoria de ciência observa que o mar talvez tenha saído ganhando. { $god } discorda.
gz-meddled-2-head = { $god } dá o troco, mais ou menos
gz-meddled-2-body = { $count ->
        [one] Uma vingança divina este ano.
       *[other] { $count } vinganças divinas este ano.
    } De algum jeito, o plâncton nunca esteve tão bem.
gz-offerings-1-head = Poseidon pede desculpas
gz-offerings-1-body = Poseidon pagou { $glory } de Glória em oferendas este ano. Fontes próximas ao mar dizem que ele não sentiu nem um pouco.
gz-snubbed-1-head = Deuses curtem visitas tranquilas
gz-snubbed-1-body = { $count } visitas este ano terminaram sem nenhuma peça. O Olimpo está preocupado. O que estão tramando?
gz-challenge-1-head = Poseidon passa na prova do Olimpo
gz-challenge-1-body = Desafio cumprido: { $title }. Os examinadores exigem recontagem.
gz-power-1-head = Novo poder para Poseidon
gz-power-1-body = Poseidon agora pode usar { $power }. O Olimpo começou a trancar as portas à noite.
gz-heat-1-head = O mar ferve
gz-heat-1-body = { $count ->
        [one] Uma onda de calor cozinhou as águas rasas este ano.
       *[other] { $count } ondas de calor cozinharam as águas rasas este ano.
    } Hélio emitiu um comunicado: “Não fui eu”.
gz-vents-1-head = Fonte esfria
gz-vents-1-body = { $count ->
        [one] Uma fonte hidrotermal se apagou este ano.
       *[other] { $count } fontes hidrotermais se apagaram este ano.
    } Hefesto nega ter deixado a forja desligada.
gz-boom-1-head = Explosão: { $species }
gz-boom-1-body = Alta de { $pct }% sobre o ano passado. Ninguém no Olimpo consegue explicar, então pararam de tentar.
gz-boom-2-head = Para onde se olha: { $species }
gz-boom-2-body = Os números subiram { $pct }% este ano. Deméter pediu a receita.
gz-quiet-1-head = Nada acontece no mar
gz-quiet-1-body = Nossos repórteres esperaram o ano todo por notícias. O mar não colaborou. Zeus chamou de “o melhor ano em muito tempo”.
gz-quiet-2-head = O mar: continua lá
gz-quiet-2-body = Um ano calmo debaixo das ondas. O Olimpo desconfia que as criaturas estão guardando alguma coisa.
# Como vai uma espécie: o cartão do painel, os avisos de Tritão e as causas de um colapso.
doing-title = Como está indo
doing-growing = Crescendo, { $percent }% por estação
doing-steady = Estável
doing-shrinking = Encolhendo, { $percent }% por estação
doing-crash-in =
    { $seasons ->
        [one] Colapsa na próxima estação nesse ritmo
       *[other] Colapsa em cerca de { $seasons } estações nesse ritmo
    }
doing-new = Nova demais para dizer para onde vai
doing-last-season = Última estação
doing-so-far = Esta estação até agora
doing-gained = Ganhou
doing-lost = Perdeu
doing-needs = Do que precisa
doing-tip = Tritão: { $text }
loss-age = Velhice
loss-crowding = Superlotação
loss-cold = Frio demais
loss-heat = Quente demais
loss-habitat = Fora do seu ambiente
loss-eaten = Comido por: { $species }
need-light = Luz do sol
need-sulfide = Química das fontes
need-methane = Metano das exsudações
need-nitrate = Nitrato
need-iron = Ferro
need-silica = Sílica
need-food = Comida
need-warmth = Temperatura
need-room = Espaço
need-safety = A salvo de predadores
need-breeding = Reprodução
need-word-plenty = De sobra
need-word-enough = Suficiente
need-word-low = Pouco
need-word-scarce = Escasso
need-word-limit = { $text } · está segurando
need-warmth-value = { $temp } °C, gosta de { $low } a { $high }
need-breeding-on = Na temporada
need-breeding-off = Fora da temporada
need-room-tight = Apertado demais
need-safety-low = Muito caçado
cause-eaten = É comido mais rápido do que cresce, principalmente por { $species }.
cause-hunger = Não está achando comida suficiente.
cause-nutrient = Está faltando { $text }.
cause-light = Chega pouca luz do sol até ele.
cause-sulfide = Chega pouca química das fontes até ele.
cause-methane = Chega pouco metano das exsudações até ele.
cause-cold = A água está fria demais para ele.
cause-heat = A água está quente demais para ele.
cause-habitat = Boa parte foi parar onde não consegue sobreviver.
cause-crowding = Está apertado demais, então está diminuindo.
cause-off-season = Está fora da temporada de reprodução, então cresce devagar.
cause-none = Nada está segurando.
hint-power = { $power } ajudaria, Senhor.
hint-hunters = Caçadores de { $species } ajudariam, Senhor: { $list }.
hint-no-hunters = Nada neste mar caça { $species } ainda.
hint-food = Ajude a comida dele a crescer: { $list }.
hint-temp = Vai melhor entre { $low } e { $high } °C. A camada Bom lar mostra onde.
log-shrinking = { $species }: caindo rápido
feed-shrinking = { $text } Cerca de { $seasons } estações antes de colapsar, Senhor.
feed-shrinking-one = { $text } Colapsa na próxima estação se nada mudar, Senhor.
feed-why = Por quê: { $text }
layer-fit = Bom lar para a espécie escolhida
legend-fit-low = não vive aqui
legend-fit-high = prospera
legend-fit-note = Luz do sol, nutrientes, temperatura e comida, agora. Sem contar predadores.
zone-trend-up = Crescendo
zone-trend-down = Encolhendo
legend-fit = Bom lar para { $species }
sp-show-fit = Mostrar onde iria bem

# Label over a working power: what has changed in the life there since it was used.
cast-plankton = Plâncton
cast-grazers = Herbívoros
cast-change = { $who } { $pct }

# Zone panel: newcomers only settle where Poseidon has used a power lately.
zone-chip-tended = Cuidada
zone-tended = Recém-chegados podem se fixar aqui por mais { $seasons } { $seasons ->
        [one] estação
       *[other] estações
    }.
zone-untended = Sem cuidado: nenhum recém-chegado se fixa aqui. Use um poder por perto para chamá-los.

# Trouble Triton warns of a season ahead, and the power that answers it.
log-heatwave-coming = Onda de calor a caminho
feed-heatwave-coming = Senhor, Hélio está se aquecendo para uma onda de calor no próximo verão. Corais e kelp cozinham nela. Agite as correntes sobre eles quando chegar: a água fria de baixo alivia o calor.
log-dead-zone-coming = Zona morta a caminho
feed-dead-zone-coming = Uma grande floração está morrendo e afundando aqui. Na próxima estação, a decomposição vai esgotar o oxigênio lá embaixo e sufocar tudo o que vive ali. Agite as correntes sobre ela antes e a água continua fresca.
log-dead-zone = Zona morta
feed-dead-zone = A água sob esta floração ficou sem oxigênio, como o golfo do México quase todo verão. Agite as correntes sobre ela para levar oxigênio para baixo antes que os animais sufoquem.

# Added to every opening line: new species only settle where the player uses powers.
opening-tend = Mas nada de novo virá sozinho. A vida segue a sua mão: use um poder perto de casa e os recém-chegados vão se fixar onde você trabalhou.

# Combos: a power used at the right moment does more.
log-combo-tidal = Redemoinho de maré!
feed-combo-tidal = Você agitou numa maré de sizígia: a lua puxa junto e a água se revira com o dobro da força.
log-combo-storm = Floração de tempestade!
feed-combo-storm = Você semeou numa tempestade: o ferro caiu sobre todo o nitrato que a tempestade trouxe. Vem aí uma floração.
log-combo-song = Canto viajante!
feed-combo-song = Você agitou onde a concha canta: a corrente leva o canto, que toca por mais uma estação.

# Deaths in a dead zone, in the species drawer.
loss-suffocated = Sufocado numa zona morta
cause-suffocated = Uma zona morta: a floração apodrecida esgotou o oxigênio lá embaixo.

## Needs bubbles over the sea
scout-untended = Esperando água cuidada
scout-hungry = Comida aqui: { $percent }% do que precisa
scout-coming = A caminho: { $percent }%
scout-and-more = { $species } e mais { $count }
scout-use = Usar { $power }

# Flow layers: currents, rising and sinking water, and both in 3D.
layer-currents = Correntes
layer-updown = Água que sobe e desce
layer-flow3d = Correntes em 3D
legend-colder = mais fria que o normal
legend-warmer = mais quente que o normal
legend-currents-note = As setas seguem a corrente, aceleradas para você ver. As correntes levam água quente e fria com elas.
legend-currents-deep = Não há correntes nesta profundidade. Só as camadas iluminada e de penumbra se deslocam.
legend-rising = subindo
legend-sinking = descendo
legend-updown-note = A água que sobe traz água fria e rica em nutrientes lá de baixo. Tempestades, vento, marés e Agitar correntes aumentam isso.
legend-flow3d-note = As setas mostram para onde a água vai, coloridas pela temperatura e aceleradas para você ver.

# Animals on the move between patches
log-wander = { $species } em movimento
feed-wander-hunger = Pouca comida para tantos. Um grupo de { $species } partiu em busca de águas melhores.
feed-wander-crowding = Apertados demais, um grupo de { $species } partiu para águas mais espaçosas.
feed-wander-hunted = { $eaters } não paravam de caçá-los, então um grupo de { $species } partiu para águas mais seguras.
log-wander-arrived = { $species } chegaram a novas águas
feed-wander-arrived = O grupo viajante de { $species } chegou a novas águas com { $percent }% dos membros.
log-wander-lost = { $species } morreram de fome no caminho
feed-wander-lost = O grupo viajante de { $species } não achou nada para comer no caminho. Águas boas entre dois lugares deixam os grupos atravessar.
