# Sea Keeper: Español (Spanish)

language-name = Español

## Main menu

menu-title = SEA KEEPER
menu-intro = El mar está vacío y el Olimpo se ríe. Arreglemos las dos cosas.
menu-controls =
    Arrastrar con clic derecho: girar  |  rueda: zoom  |  { $pan }: mover  |  { $updown }: subir/bajar  |  { $turn }: girar
    { $powers } poderes  |  Esc cancelar  |  { $pause } pausa  |  { $speed } velocidad  |  { $overlay } capas
    { $slice } corte de profundidad  |  { $saveload } guardar/cargar  |  { $mute } silencio
menu-continue = Continuar

## Starting branches

start-vents = Fumarolas
start-seeps = Filtraciones frías
start-open = Mar abierto
start-kelp = Bosque de kelp
start-reef = Arrecife de coral

## Map size (new-game menu)

map-size = Tamaño del mapa
map-size-classic = Clásico
map-size-medium = Mediano
map-size-large = Grande
map-size-huge = Enorme
map-specs = Recomendado: procesador de { $cores } núcleos, { $ram } GB de memoria, { $gpu }.
map-gpu-integrated = gráficos integrados
map-gpu-dedicated = gráficos tipo GTX 1060, RX 580 o Apple M1
map-specs-note = Son estimaciones. Los mapas más grandes piden sobre todo un procesador más rápido.

## Codex tabs

tab-vents = Fumarolas
tab-seeps = Filtraciones
tab-open = Mar abierto
tab-kelp = Kelp
tab-reef = Arrecife

## Branch names inside sentences

branch-vents = fumarolas
branch-seeps = filtraciones frías
branch-open = mar abierto
branch-kelp = bosque de kelp
branch-reef = arrecife de coral

## HUD

hud-codex = Códice
speed-mult = { $mult }x
## Seasons

season-spring = Primavera
season-summer = Verano
season-autumn = Otoño
season-winter = Invierno

## Depth bands

band-sunlit = Zona iluminada
band-twilight = Zona crepuscular
band-midnight = Zona de medianoche
band-abyss = Abismo
band-seafloor = Fondo marino
view-surface = superficie
view-twilight = zona crepuscular
view-midnight = zona de medianoche
view-abyss = abismo

## Overlays

## Powers

power-earth-shake = Terremoto
power-stir-currents = Agitar corrientes
power-seed-waters = Sembrar las aguas
power-raise-seabed = Alzar el lecho
power-help-earth-shake = Terremoto: alza el fondo marino y abre una fumarola hidrotermal, o sella una apuntándole. Las fumarolas alimentan vida quimiosintética durante décadas y luego se apagan. Las fumarolas reales se agrupan a lo largo de las dorsales oceánicas, así que prueba cerca de la dorsal. Si sacudes un montículo pálido de la ladera oeste, despertarás una filtración fría: metano lento que nunca se agota.
power-help-stir-currents = Agitar corrientes: refuerza el afloramiento en un área de 5x5 durante dos estaciones. El agua profunda, fría y rica sube hacia la luz, y el plancton la sigue. En la costa poco profunda alimenta el kelp.
power-help-seed-waters = Sembrar las aguas: esparce hierro y sílice, como ceniza volcánica o polvo del desierto, en un área de 3x3. Las diatomeas necesitan ambos, y en buena parte del océano real el hierro es el ingrediente que falta.
power-help-raise-seabed = Alzar el lecho: eleva el fondo marino hasta la mitad de su profundidad (los vecinos, un cuarto). Es caro, pero crea nuevos bajíos donde pueden instalarse el kelp, el coral y las nutrias. Los bancos poco profundos están entre los caladeros más ricos de la Tierra.

## Why a power failed

err-not-enough-glory = No hay Gloria suficiente ({ $have } de { $need })
err-cooldown =
    { $ticks ->
        [one] Aún se está recargando (falta { $ticks } semana)
       *[other] Aún se está recargando (faltan { $ticks } semanas)
    }
err-out-of-bounds = Esa columna está fuera del mapa
err-no-sunlit-water = Solo se puede sembrar donde hay agua iluminada por el sol
err-already-shallow = Aquí el lecho ya está tan alto como Poseidón puede alzarlo

## Olympus's challenges

goals-all-done = Todos los desafíos cumplidos. Al Olimpo se le acabaron las ideas y, la verdad, está un poco celoso.
goal-line = * { $title } (+{ $reward }): { $text }

## Codex and species page

state-locked = bloqueada
state-eligible = podría llegar
state-establishing = asentándose
state-established = asentada
state-cooldown = se fue, puede volver
info-nobody-yet = nadie todavía
info-lives-in = Vive en: { $bands }, de { $low } a { $high } °C
info-on-vent = , sobre una fumarola
info-near-vent =
    { $zones ->
        [one] , a { $zones } zona de una fumarola como máximo
       *[other] , a { $zones } zonas de una fumarola como máximo
    }
list-sep = ,{" "}
food-symbiont = sulfuro, gracias a bacterias que viven en su interior
energy-light = Luz
energy-sulfide = Sulfuro
energy-methane = Metano

## Zone inspector

zone-empty = vacía
## Saves

save-done = Guardado. Hasta a los dioses les gustan los puntos de control.
save-failed = No se pudo guardar: { $error }
load-done = Cargado. El mar recuerda.
load-failed = No se pudo cargar: { $error }
load-failed-mods = No se pudo cargar: { $error }. Este mundo se creó con estos mods: { $wanted }. Cargados ahora: { $loaded }. Activa los mismos mods en Ajustes, Mods, y reinicia.
load-none = Todavía no hay guardado rápido. Pulsa { $key } para guardar.
welcome-back = Bienvenido de nuevo, Señor. El mar siguió adelante sin ti, más o menos.

## Triton's feed

opening-vents = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Al menos la fumarola de la dorsal está caliente y las bacterias ya se mudaron.
opening-seeps = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Allá abajo, en la ladera, sale gas natural del barro y los microbios se lo están comiendo. Lento, constante y con olor a huevo podrido. ¡Hogar, dulce hogar!
opening-open = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Un poco de sol, unas cuantas diatomeas. Algo es algo.
opening-kelp = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Pero la costa es fresca y rocosa, y el kelp ha echado raíces. Cuidado con los erizos.
opening-reef = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Allá en el sur el agua es cálida y clara, y los corales se han instalado. Atento a las olas de calor y a las estrellas de mar con ambiciones.
flavor-spring = Perséfone ha vuelto. Se viene una floración de plancton.
flavor-summer = Verano. Helios está en plena forma y el agua de la superficie se queda quieta.
flavor-autumn = Perséfone vuelve a bajar. El agua empieza a mezclarse otra vez.
flavor-winter = Invierno. Deméter está de morros y las tormentas revuelven las profundidades.
feed-arrived = Tritón toca la caracola: ¡se avistó { $species }! Mantenlas alimentadas hasta que se asienten.
feed-spread = Llevados por las corrientes profundas, { $species } encontraron un nuevo hogar.
feed-established = { $species } se instaló como en casa. El Olimpo está levemente impresionado.
feed-failed = { $species } se rindió y se fue. Faltaba algo: comida, calor o espacio.
feed-collapsed = { $species } se está desplomando. Zeus se ríe tanto que se le cayó un rayo.
feed-recolonizing = Hemos perdido hasta el último ejemplar de { $species }. Puede que vuelvan si vuelve la comida.
feed-vent-opened = La tierra tiembla y una nueva fumarola empieza a eructar sulfuro. Precioso.
feed-seep-woken = La ladera se estremece y el barro se agrieta. El gas natural empieza a filtrarse, despacio, como lo hará durante miles de años. Paciencia, Señor.
feed-vent-sealed = Sellaste una fumarola. Sus vecinos no están nada contentos.
feed-vent-waning = Señor, una fumarola está jadeando. ¿Sacudimos una nueva por aquí cerca?
feed-vent-died = Una fumarola se ha enfriado. Sus gusanos tubícolas no durarán mucho.
feed-storm = Tu hermano está otra vez tirándole rayos a nuestro plancton. (Una tormenta revuelve el agua.)
feed-heatwave = Helios está presumiendo. Una ola de calor marina este verano; las anchovetas están sudando.
feed-stir = Las corrientes se agitan. Los nutrientes profundos suben hacia la luz.
feed-seed = Llueven hierro y sílice. Las diatomeas te mandan sus gracias.
feed-raise = El lecho marino se levanta. En algún lugar, un lenguado confundido de repente está tomando el sol.

## Species

species-sulfur_bacteria = Bacterias oxidantes de azufre
species-sulfur_bacteria-fact = Bacterias como Beggiatoa forman tapetes blancos sobre las rocas de las fumarolas y obtienen su energía del sulfuro de hidrógeno en lugar de la luz solar.
species-vent_archaea = Arqueas termófilas
species-vent_archaea-fact = Algunos microbios de las fumarolas prosperan por encima de 100 °C. Uno de ellos, Methanopyrus kandleri, ha crecido a 122 °C en el laboratorio.
species-giant_tubeworm = Gusano tubícola gigante
species-giant_tubeworm-fact = Riftia pachyptila no tiene boca ni intestino. Las bacterias que viven dentro de su cuerpo convierten las sustancias químicas de la fumarola en su alimento.
species-vent_mussel = Mejillón de fumarola
species-vent_mussel-fact = Los mejillones Bathymodiolus guardan en sus branquias bacterias que los alimentan, y aun así también pueden filtrar comida del agua.
species-vent_shrimp = Camarón de fumarola
species-vent_shrimp-fact = Los camarones Rimicaris pululan sobre las chimeneas. Casi ciegos de adultos, perciben el tenue brillo infrarrojo de las fumarolas calientes.
species-pompeii_worm = Gusano de Pompeya
species-pompeii_worm-fact = Alvinella pompejana vive en tubos sobre las paredes de chimeneas ardientes y es uno de los animales más resistentes al calor que se conocen. Un vellón de bacterias le cubre la espalda.
species-vent_limpet = Lapa de fumarola
species-vent_limpet-fact = Las lapas de fumarola raspan las películas de bacterias de las rocas y pueden alfombrar las superficies alrededor de una fumarola.
species-yeti_crab = Cangrejo yeti
species-yeti_crab-fact = Los cangrejos yeti Kiwa cultivan bacterias en sus brazos peludos y los agitan en el agua de la fumarola para cosechar su propia comida.
species-vent_crab = Cangrejo de fumarola
species-vent_crab-fact = Los cangrejos Bythograea son los grandes depredadores de muchas fumarolas del Pacífico y les arrancan a mordiscos los penachos rojos a los gusanos tubícolas.
species-vent_eelpout = Viruela de fumarola
species-vent_eelpout-fact = La viruela de fumarola Thermarces cerberus debe su nombre a Cerbero, el perro de tres cabezas que guarda el inframundo de Hades.
species-vent_octopus = Pulpo de fumarola
species-vent_octopus-fact = Vulcanoctopus hydrothermalis es un pulpo pequeño, pálido y casi ciego que caza en los campos de fumarolas de la dorsal del Pacífico Oriental.
species-squat_lobster = Langostilla
species-squat_lobster-fact = Las langostillas Munidopsis carroñean alrededor de las fumarolas y por todo el fondo profundo, y se comen lo que caiga.
species-methane_archaea = Arqueas comedoras de metano
species-methane_archaea-fact = Las arqueas ANME se asocian con bacterias reductoras de sulfato en diminutos grumos que convierten el metano en sulfuro. En el barro del fondo se comen casi todo el metano antes de que escape.
species-seep_tubeworm = Gusano tubícola de filtración
species-seep_tubeworm-fact = Los gusanos Lamellibrachia de las filtraciones del golfo de México crecen tan despacio que se cree que los más grandes superan los 250 años. Sus raíces enterradas extraen sulfuro del barro.
species-seep_mussel = Mejillón de filtración
species-seep_mussel-fact = Los mejillones Bathymodiolus childressi guardan en sus branquias bacterias que comen metano. En la práctica, funcionan a gas natural.
species-seep_clam = Almeja blanca gigante
species-seep_clam-fact = Las almejas vesicómidas hunden el pie en el barro para absorber sulfuro para las bacterias de sus branquias. A diferencia de la mayoría de las almejas, su sangre es roja por la hemoglobina.
species-ice_worm = Gusano de hielo
species-ice_worm-fact = Los gusanos de hielo se descubrieron en 1997 excavando en montículos de hielo de metano en el fondo del golfo de México, donde pastan microbios.
species-hagfish = Mixino
species-hagfish-fact = Si agarras un mixino, suelta una baba que se hincha unas 10 000 veces su volumen en menos de medio segundo. Luego se hace un nudo a sí mismo para limpiarse.
species-seep_sea_star = Estrella de mar de filtración
species-seep_sea_star-fact = Las estrellas de mar se comen los mejillones abriéndoles un poco la concha, metiendo su propio estómago dentro y digiriéndolos en su concha.
species-diatoms = Diatomeas
species-diatoms-fact = Las diatomeas fabrican conchas de vidrio con sílice y, entre todas, producen aproximadamente una quinta parte del oxígeno que se genera en la Tierra cada año.
species-coccolithophores = Cocolitofóridos
species-coccolithophores-fact = Los cocolitofóridos se acorazan con placas de caliza. Los acantilados blancos de Dover están hechos en gran parte de sus restos antiguos.
species-dinoflagellates = Dinoflagelados
species-dinoflagellates-fact = Algunos dinoflagelados brillan en azul cuando se los perturba, y eso es lo que hace que las olas centelleen de noche.
species-prochlorococcus = Prochlorococcus
species-prochlorococcus-fact = Prochlorococcus es el organismo fotosintético más pequeño y abundante de la Tierra, con unas 3 mil cuatrillones de células.
species-copepods = Copépodos
species-copepods-fact = Los copépodos, crustáceos diminutos del tamaño de un grano de arroz, quizá sean los animales más numerosos de la Tierra.
species-krill = Kril
species-krill-fact = El kril antártico podría ser la especie de animal salvaje con mayor peso total: cientos de millones de toneladas.
species-salps = Salpas
species-salps-fact = Las salpas generan por gemación largas cadenas de clones, así que un enjambre puede extenderse por enormes áreas del océano en semanas.
species-anchovy = Anchoveta
species-anchovy-fact = La anchoveta peruana sostiene una de las mayores pesquerías de una sola especie del planeta.
species-sardine = Sardina
species-sardine-fact = Cada invierno, miles de millones de sardinas suben por la costa este de Sudáfrica en el Sardine Run, perseguidas por delfines, tiburones y aves marinas.
species-lanternfish = Pez linterna
species-lanternfish-fact = Los peces linterna hacen la mayor migración diaria de la Tierra: suben cientos de metros para comer de noche y se hunden de día.
species-moon_jelly = Medusa luna
species-moon_jelly-fact = La medusa luna no tiene cerebro, corazón ni sangre, y aun así prospera en mares donde los peces han sido sobreexplotados.
species-humboldt_squid = Calamar de Humboldt
species-humboldt_squid-fact = El calamar de Humboldt hace destellar su piel en rojo y blanco a toda velocidad; por eso los pescadores mexicanos los llaman diablos rojos.
species-bluefin_tuna = Atún rojo
species-bluefin_tuna-fact = El atún rojo mantiene sus músculos natatorios más calientes que el agua que lo rodea, un truco raro entre los peces que le permite cazar en mares fríos.
species-leatherback = Tortuga laúd
species-leatherback-fact = La tortuga laúd se alimenta casi solo de medusas y puede bucear a más de 1000 metros de profundidad para encontrarlas.
species-grenadier = Granadero
species-grenadier-fact = Los granaderos, también llamados colas de rata, están entre los peces más abundantes del fondo profundo y encuentran comida en parte por el olfato.
species-giant_kelp = Kelp gigante
species-giant_kelp-fact = El kelp gigante puede crecer unos 60 centímetros en un solo día, uno de los ritmos de crecimiento más rápidos de cualquier ser vivo.
species-sea_lettuce = Lechuga de mar
species-sea_lettuce-fact = La lechuga de mar es un alga verde tan fina como el papel de seda: sus láminas tienen solo dos células de grosor.
species-purple_urchin = Erizo morado
species-purple_urchin-fact = Sin depredadores cerca, los erizos morados pueden podar un bosque de kelp hasta la roca desnuda, un desierto de erizos que puede durar décadas.
species-red_abalone = Abulón rojo
species-red_abalone-fact = Los abulones forran sus conchas con nácar, hecho de diminutas teselas de caliza apiladas como ladrillos con mortero.
species-sea_otter = Nutria marina
species-sea_otter-fact = Las nutrias marinas tienen el pelaje más denso de todos los animales, hasta un millón de pelos por pulgada cuadrada, porque no tienen grasa.
species-sheephead = Vieja de California
species-sheephead-fact = Todas las viejas de California nacen hembras. Las hembras más grandes se convierten después en machos, con colores nuevos incluidos.
species-harbor_seal = Foca común
species-harbor_seal-fact = Cuando la foca común bucea, su ritmo cardíaco puede bajar a una décima parte del normal para ahorrar oxígeno.
species-reef_coral = Coral formador de arrecifes
species-reef_coral-fact = Los corales de arrecife son animales que cultivan algas dentro de sus propias células. Si el agua se calienta uno o dos grados de más, expulsan las algas y se vuelven blancos: eso es el blanqueamiento del coral.
species-turf_algae = Algas de césped
species-turf_algae-fact = Las algas de césped son praderas de algas cortas y de crecimiento rápido. Si nada las pasta, asfixian a los corales jóvenes.
species-parrotfish = Pez loro
species-parrotfish-fact = El pez loro raspa las algas del coral con dientes en forma de pico y tritura la roca con ellas. Uno grande puede expulsar en sus heces cientos de kilos de arena blanca y fina al año.
species-crown_of_thorns = Estrella corona de espinas
species-crown_of_thorns-fact = La estrella corona de espinas come coral sacando el estómago por la boca y digiriendo el tejido vivo allí mismo.
species-sea_cucumber = Pepino de mar
species-sea_cucumber-fact = Algunos pepinos de mar se defienden lanzando hilos pegajosos, o incluso sus propias tripas, y después los regeneran.
species-reef_sponge = Esponja de arrecife
species-reef_sponge-fact = Las esponjas son animales sin músculos, nervios ni órganos. Bombean agua de mar por diminutos poros, cuelan bacterias y migajas, y muchas llenan su cuerpo de sustancias de sabor horrible, así que casi nada se las come.
species-sea_bunny = Conejito de mar
species-sea_bunny-fact = Jorunna parva es una babosa marina de menos de 2,5 cm. Sus orejas de conejo son rinóforos que huelen el agua, su pelaje es un montón de bultitos erizados de varillas llamados cariofilidios y su cola esponjosa es un anillo de branquias alrededor del trasero. Toma prestadas las toxinas de las esponjas que come, así que este conejito no es un aperitivo.
species-snapping_shrimp = Camarón pistola
species-snapping_shrimp-fact = El camarón pistola cierra una pinza enorme tan rápido que dispara un chorro de agua y una burbuja que, al colapsar, aturde a sus presas. Una colonia chasquea tan fuerte que las armadas usaron su ruido para ocultar submarinos del sonar.
species-pearlfish = Pez perla
species-pearlfish-fact = Los peces perla son peces delgados y sin escamas que pasan el día escondidos dentro de un pepino de mar, colándose por su parte trasera. De noche salen a cazar camaroncitos, y unas pocas especies se comen a su anfitrión desde dentro.
species-giant_triton = Tritón gigante
species-giant_triton-fact = El tritón gigante es uno de los pocos animales que comen estrellas corona de espinas, y la gente ha soplado su concha como trompeta durante miles de años.
species-humphead_wrasse = Pez Napoleón
species-humphead_wrasse-fact = El pez Napoleón puede llegar a medir unos dos metros y es uno de los pocos peces que se comen las tóxicas estrellas corona de espinas.
species-reef_shark = Tiburón de puntas negras
species-reef_shark-fact = El tiburón de puntas negras caza en lagunas tan poco profundas que sus aletas dorsales de punta negra suelen asomar fuera del agua.
species-giant_squid = Calamar gigante
species-giant_squid-fact = El calamar gigante tiene ojos del tamaño de un plato, los más grandes de cualquier animal. Como todos los calamares, su esófago pasa por el centro de su cerebro con forma de rosquilla, así que debe cortar cada comida en bocados pequeños o arriesgarse al peor dolor de cabeza posible.
species-elephant_seal = Elefante marino del norte
species-elephant_seal-fact = Los elefantes marinos bucean a más de 1500 metros y echan la siesta durante el descenso, girando como una hoja que cae mientras duermen profundamente. En el mar se apañan con unas dos horas de sueño al día.
species-swordfish = Pez espada
species-swordfish-fact = El pez espada tiene un órgano calefactor junto a los ojos que mantiene sus ojos y su cerebro hasta 15 °C más calientes que el agua, así que ve con nitidez en el frío de las profundidades. Los adultos no tienen dientes ni escamas, solo la espada.
species-mahi_mahi = Dorado
species-mahi_mahi-fact = El dorado es uno de los peces que más rápido crecen en el mar y puede reproducirse con cuatro o cinco meses. Le encanta merodear bajo cualquier cosa que flote, de troncos a basura a la deriva, así que los pescadores construyen balsas solo para que se quede por ahí.
species-sea_lion = León marino de California
species-sea_lion-fact = Una leona marina de California llamada Ronan aprendió a mover la cabeza al ritmo de la música, incluso con canciones que nunca había oído. Hasta entonces, los científicos creían que solo los imitadores vocales, como los loros y las personas, podían seguir el ritmo.
species-sperm_whale = Cachalote
species-sperm_whale-fact = Los cachalotes emiten los sonidos más fuertes de cualquier animal, chasquidos de unos 230 decibelios, y tienen el cerebro más grande de la Tierra. Duermen la siesta colgados en vertical en el agua, como un bosque de troncos enormes dormitando.
species-cuvier_beaked_whale = Zifio de Cuvier
species-cuvier_beaked_whale-fact = Los zifios de Cuvier tienen los récords de buceo de los mamíferos: 2992 metros de profundidad, y uno aguantó bajo el agua 3 horas y 42 minutos. Solo los machos adultos tienen dientes, apenas dos, y los usan para pelear, no para comer.
species-blue_whale = Ballena azul
species-blue_whale-fact = La ballena azul es el animal más grande que ha existido, y funciona a base de kril del tamaño de un clip. Una grande puede tragarse unas 16 toneladas en un buen día.
species-humpback_whale = Ballena jorobada
species-humpback_whale-fact = Las jorobadas soplan espirales de burbujas que atrapan a los peces como una red y luego suben por el centro con la boca abierta. Los machos cantan canciones largas, y un nuevo éxito pegadizo puede pasar de ballena en ballena por todo un océano.
species-common_dolphin = Delfín común
species-common_dolphin-fact = Los delfines duermen con medio cerebro cada vez y un ojo abierto. Los delfines comunes viajan en superbancos de más de mil, lo que suma muchísimos delfines medio dormidos.
species-mako_shark = Marrajo dientuso
species-mako_shark-fact = Los marrajos dientusos son los tiburones más rápidos que se conocen y pueden saltar varios metros fuera del agua. Algunos han aterrizado dentro de barcos de pesca, que no es como los pescadores pensaban atrapar uno.
species-blue_shark = Tintorera
species-blue_shark-fact = Las tintoreras recorren cuencas oceánicas enteras y a menudo cruzan el Atlántico. Las hembras tienen la piel unas dos veces más gruesa que los machos, porque el cortejo de los tiburones incluye muchos mordiscos.
species-great_white = Gran tiburón blanco
species-great_white-fact = Los grandes blancos son en parte de sangre caliente y pueden mantener el estómago unos 14 °C por encima del mar, lo que les ayuda a digerir una foca más deprisa. Básicamente, una olla de cocción lenta incorporada.
species-tiger_shark = Tiburón tigre
species-tiger_shark-fact = El tiburón tigre se come casi cualquier cosa. En sus estómagos han aparecido matrículas y neumáticos, y los jóvenes picotean pájaros cantores agotados que caen al mar durante la migración.
species-bottlenose_dolphin = Delfín mular
species-bottlenose_dolphin-fact = Los delfines mulares tienen silbidos característicos que funcionan como nombres, y reconocen los de viejos compañeros tras 20 años separados. La mayoría de nosotros no lo consigue en una reunión de antiguos alumnos.
species-orca = Orca
species-orca-fact = Las orcas cazan focas, tiburones, delfines e incluso ballenas azules. Frente a Sudáfrica, dos orcas llamadas Port y Starboard matan grandes tiburones blancos y solo se comen el hígado, y los grandes blancos prácticamente se han ido de la zona.

## Olympus's challenges

goal-first_life-title = Hágase el moco
goal-first_life-text = Consigue que una segunda especie se asiente para siempre.
goal-first_life-done = ¡Vida! Técnicamente. Zeus dice que las bacterias no cuentan. Zeus se equivoca: ellas inventaron la fotosíntesis y la quimiosíntesis.
goal-try_powers-title = Calentando músculos
goal-try_powers-text = Usa una vez cada uno: Terremoto, Agitar corrientes y Sembrar las aguas.
goal-try_powers-done = El fondo tembló, las corrientes se agitaron, el agua brilló. Anfitrite te pide que limpies el tridente.
goal-second_vent-title = Rompe la corteza
goal-second_vent-text = Ten dos fumarolas abiertas al mismo tiempo.
goal-second_vent-done = Dos fumarolas. Los campos de fumarolas reales se agrupan a lo largo de las dorsales, así que los vecinos se sentirán como en casa.
goal-grazers-title = Algo que se come algo
goal-grazers-text = Asienta cualquier especie de nivel 2.
goal-grazers-done = Una cadena alimentaria de dos eslabones. Hades la llama "pareja alimentaria".
goal-tubeworms-title = Penachos rojos
goal-tubeworms-text = Asienta gusanos tubícolas gigantes.
goal-tubeworms-done = Los gusanos tubícolas no tienen boca ni intestino. Dejan que las bacterias de su interior coman por ellos. Muy de la realeza.
goal-five-title = Un mar modesto
goal-five-text = Ten cinco especies asentadas a la vez.
goal-five-done = Cinco especies. El Olimpo ha dejado de reírse y ha empezado a entornar los ojos.
goal-krill-title = Llegó el kril
goal-krill-text = Asienta el kril.
goal-krill-done = Ha llegado el kril. En algún lugar, una ballena siente una vaga esperanza.
goal-both-title = Dos mundos
goal-both-text = Asienta tres especies en las fumarolas y tres en mar abierto.
goal-both-done = La luz del sol y el sulfuro, ambos trabajando para ti. Helios está molesto por ser solo la mitad de la historia.
goal-three_vents-title = Anillo de fuego
goal-three_vents-text = Ten tres fumarolas abiertas a la vez.
goal-three_vents-done = Tres fumarolas. Hefesto quiere saber quién ha estado usando su fragua.
goal-faces-title = Algo con cara
goal-faces-text = Asienta cualquier especie de nivel 3.
goal-faces-done = ¡Un depredador! Zeus ha dejado de mandar rayos y ha empezado a mandar notitas.
goal-otters-title = Nutrias, por favor
goal-otters-text = Asienta nutrias marinas en la costa del kelp.
goal-otters-done = Las nutrias se comen los erizos, los erizos dejan de comerse el kelp y el kelp vuelve. Los ecólogos lo llaman cascada trófica. Las nutrias lo llaman almuerzo.
goal-lanternfish-title = Turno de noche
goal-lanternfish-text = Asienta peces linterna.
goal-lanternfish-done = Los peces linterna suben cada noche por miles de millones. Hubo operadores de sonar que los confundieron con el fondo marino.
goal-ten-title = Un mar como es debido
goal-ten-text = Ten diez especies asentadas a la vez.
goal-ten-done = Diez especies. Deméter pregunta si aceptas aprendices.
goal-raise-title = Paisajismo
goal-raise-text = Alza el lecho marino en algún lugar. Los nuevos bajíos son nuevos hogares para el kelp y el coral.
goal-raise-done = En los mitos arrancaste un pedazo de Cos para lanzárselo a un gigante, y se convirtió en la isla de Nísiros. Un banco poco profundo es más amable con los vecinos. Los reales, como el banco de Georges, son puntos calientes de pesca.
goal-triton-title = Tocayo
goal-triton-text = Asienta tritones gigantes en el arrecife.
goal-triton-done = ¡Tritones gigantes! Se comen las estrellas corona de espinas, y sus conchas son una trompeta excelente. Algo sé de eso, Señor.
goal-three_gardens-title = Cinco jardines
goal-three_gardens-text = Asienta tres especies en cada uno: fumarolas, filtraciones, mar abierto, kelp y arrecife.
goal-three_gardens-done = Fumarolas, filtraciones, mar abierto, kelp y arrecife, todo tuyo. Anfitrite ha empezado a llamarlo "nuestro" océano.
goal-fifteen-title = Rebosante
goal-fifteen-text = Ten quince especies asentadas a la vez.
goal-fifteen-done = Quince especies. El Olimpo ha dejado de reírse oficialmente.
goal-copepods-title = Pequeños pero poderosos
goal-copepods-text = Asienta copépodos.
goal-copepods-done = Los copépodos quizá sean los animales más numerosos de la Tierra. Muchos suben cientos de metros cada noche para comer y vuelven a bajar al amanecer.
goal-abalone-title = Caracol de lujo
goal-abalone-text = Asienta abulón rojo.
goal-abalone-done = El abulón rojo es el más grande del mundo, con conchas de hasta unos 30 cm. Técnicamente, sigue siendo un caracol marino.
goal-parrotfish-title = Fabricantes de arena
goal-parrotfish-text = Asienta peces loro.
goal-parrotfish-done = Los peces loro raspan algas de la roca de coral y expulsan la roca molida como arena. Uno grande produce cientos de kilos al año. Disfruta la playa.
goal-seep_tubeworms-title = Penachos fríos
goal-seep_tubeworms-text = Asienta gusanos tubícolas de filtración.
goal-seep_tubeworms-done = Los gusanos tubícolas de las filtraciones crecen muy despacio. Se cree que algunos viven más de 250 años, de los animales más longevos que se conocen.
goal-open_six-title = Desierto azul en flor
goal-open_six-text = Ten seis especies de mar abierto asentadas.
goal-open_six-done = Casi todo el mar abierto es un desierto azul pobre en nutrientes. Seis especies aquí ya son multitud.
goal-kelp_four-title = Bosque submarino
goal-kelp_four-text = Ten cuatro especies del bosque de kelp asentadas.
goal-kelp_four-done = El kelp gigante puede crecer cerca de medio metro al día, uno de los seres que más rápido crecen en la Tierra.
goal-reef_four-title = Arrecife con vistas
goal-reef_four-text = Ten cuatro especies del arrecife de coral asentadas.
goal-reef_four-done = Los arrecifes de coral cubren mucho menos del uno por ciento del fondo marino, pero albergan cerca de una cuarta parte de las especies marinas conocidas.
goal-seep_garden-title = Barro con pulso
goal-seep_garden-text = Ten cuatro especies de las filtraciones frías asentadas.
goal-seep_garden-done = Cuatro especies que viven del gas que se escapa del barro. Los microbios de las filtraciones se comen buena parte de ese metano antes de que llegue al aire.
goal-bait_ball-title = Bola de cebo
goal-bait_ball-text = Asienta anchovetas.
goal-bait_ball-done = Las anchovetas se apiñan en bolas apretadas cuando las cazan, así cada pez tiene menos probabilidad de ser el que se comen. La unión hace la fuerza, casi siempre.
goal-hagfish-title = Hora de la baba
goal-hagfish-text = Asienta mixinos.
goal-hagfish-done = Un mixino puede llenar un cubo de baba en segundos. Los tiburones que lo muerden suelen retirarse con arcadas.
goal-osedax-title = Buen provecho óseo
goal-osedax-text = Asienta gusanos come huesos en la caída de ballena.
goal-osedax-done = Los gusanos Osedax no tienen boca ni intestino. Disuelven el hueso de ballena con ácido y dejan que las bacterias de sus raíces hagan la digestión. Solo las hembras crecen tanto; los machos son diminutos y viven dentro de ellas.
goal-big_game-title = Caza mayor
goal-big_game-text = Asienta cualquier especie de nivel 5.
goal-big_game-done = Se ha mudado algo lo bastante grande para comerse un atún. Zeus ha preguntado, muy casualmente, si muerde.
goal-leviathan-title = Leviatán
goal-leviathan-text = Asienta cualquier animal de nivel 6: una ballena, un delfín, una orca o un gran tiburón.
goal-leviathan-done = Un superdepredador en tu mar. Zeus se ha quedado muy callado. Hera dice que así suena la envidia.

## Settings screen

settings-title = Ajustes
settings-open = Ajustes
settings-done = Listo
settings-reset-tab = Restablecer esta página
settings-on = Sí
settings-off = No
settings-tab-general = General
settings-tab-audio = Sonido
settings-tab-display = Pantalla
settings-tab-controls = Controles
settings-general-language = Idioma
settings-general-autosave = Autoguardado
settings-general-where = Los ajustes se guardan en:
settings-audio-master = Volumen general
settings-audio-music = Música
settings-audio-ambience = Mar ambiente
settings-audio-effects = Efectos de sonido
settings-audio-mute = Silenciar todo
settings-audio-life = Vida marina
settings-audio-background = Silenciar en segundo plano
settings-audio-note = El mar ambiente es el rumor del agua y las llamadas lejanas. La vida marina es el sonido de las especies que se han asentado en tu mar.
settings-tab-graphics = Gráficos
settings-graphics-preset = Calidad
settings-graphics-low = Baja
settings-graphics-medium = Media
settings-graphics-high = Alta
settings-graphics-custom = Personalizada
settings-graphics-scale = Resolución de renderizado
settings-graphics-aa = Suavizar bordes
settings-graphics-bloom = Resplandor
settings-graphics-particles = Nieve marina y rayos de luz
settings-graphics-distance = Distancia de las criaturas
settings-graphics-crowds = Criaturas por zona
settings-graphics-haze = Bruma lejana
settings-graphics-frame-cap = Límite de fotogramas
settings-graphics-unlimited = Sin límite
settings-graphics-fps = { $fps } fps
settings-graphics-background = Ahorrar energía en pausa o en segundo plano
settings-graphics-power-gpu = Usar la gráfica de bajo consumo
settings-graphics-power-note = En portátiles con dos gráficas, la de bajo consumo gasta menos batería pero dibuja menos fotogramas. El cambio se aplica la próxima vez que abras Sea Keeper.
settings-graphics-note = Los ajustes más bajos ayudan a los ordenadores lentos. Por debajo del 100 %, el mar se dibuja con menos píxeles y se estira, y el texto sigue nítido.
settings-display-mode = Modo de ventana
settings-display-windowed = Ventana
settings-display-borderless = Pantalla completa sin bordes
settings-display-fullscreen = Pantalla completa
settings-display-resolution = Tamaño de ventana
settings-display-resolution-note = El tamaño de ventana solo se aplica en modo ventana.
settings-display-vsync = Sincronización vertical
settings-display-ui-scale = Tamaño de la interfaz
settings-camera-rotate = Velocidad de giro de cámara
settings-camera-zoom = Velocidad de zoom de cámara
settings-camera-pan = Velocidad de desplazamiento de cámara
settings-camera-invert = Invertir arrastre vertical
settings-controls-press = Pulsa una tecla...
settings-controls-help =
    Haz clic en una tecla y pulsa la nueva (Esc cancela). Si la tecla ya está en uso, se intercambian.
    Fijos: arrastrar con clic derecho gira, la rueda hace zoom, arrastrar con clic central mueve, Mayús+clic sigue apuntando, Esc cancela o abre el menú.
action-pan-forward = Mover adelante
action-pan-back = Mover atrás
action-pan-left = Mover a la izquierda
action-pan-right = Mover a la derecha
action-rise = Subir cámara
action-sink = Bajar cámara
action-turn-left = Girar a la izquierda
action-turn-right = Girar a la derecha
action-center = Centrar en la zona
action-power-1 = Sacudir la tierra
action-power-2 = Agitar las corrientes
action-power-3 = Sembrar las aguas
action-power-4 = Elevar el fondo marino
action-pause = Pausa
action-speed-1 = Velocidad 1x
action-speed-3 = Velocidad 3x
action-speed-10 = Velocidad 10x
action-speed-30 = Velocidad 30x
action-overlay = Cambiar capa
action-shallower = Ver menos profundo
action-deeper = Ver más profundo
action-quicksave = Guardado rápido
action-quickload = Carga rápida
action-mute = Silencio
action-hide-hud = Ocultar la interfaz
hud-hidden-hint = Interfaz oculta. Haz clic o pulsa una tecla para que vuelva.
key-space = Espacio
action-tilt-up = Inclinar arriba
action-tilt-down = Inclinar abajo
action-prev-power = Poder anterior
action-next-power = Poder siguiente
action-cycle-speed = Cambiar velocidad
action-drawer = Abrir o cerrar el panel
action-codex = Códice
settings-controls-keyboard = Teclado y ratón
settings-controls-controller = Mando
settings-controller-connected = Mando conectado: { $name }
settings-controller-none = No se encontró ningún mando. Conéctalo o emparéjalo y funcionará al momento.
settings-controller-cursor = Velocidad del cursor
settings-controller-swap = Intercambiar sticks
settings-controller-layout =
    Stick izquierdo: cursor (empuja contra un borde para desplazar)  |  Stick derecho: desplazar, o mover un panel  |  LT/RT: zoom
    A: clic  |  B: atrás  |  Start: menú
settings-controller-layout-swapped =
    Stick derecho: cursor (empuja contra un borde para desplazar)  |  Stick izquierdo: desplazar, o mover un panel  |  LT/RT: zoom
    A: clic  |  B: atrás  |  Start: menú
settings-controller-press = Pulsa un botón...
settings-controller-help =
    Haz clic en una acción y pulsa el botón nuevo (B cancela). Un botón ya en uso se intercambia, y la × lo quita.
    Los nombres siguen el mando de Xbox: A = Cruz, B = Círculo, X = Cuadrado, Y = Triángulo.

## New interface (Sea Keeper UI)

menu-kicker = POSEIDÓN
menu-choose = Elige dónde empieza la vida
menu-suggested = Empieza aquí
branch-blurb-vents = Humo negro y ardiente en una dorsal oceánica. Las bacterias comen sulfuro y los gusanos tubícolas cultivan las bacterias.
branch-blurb-open = Agua azul y soleada con plancton a la deriva. Remueve las profundidades y alimenta la floración.
branch-blurb-kelp = Una costa fresca y rocosa con un bosque bajo el agua. Mantén a raya a los erizos.
branch-blurb-seeps = Gas natural que se escapa del lodo de un talud. Lento, constante y muy apestoso.
branch-blurb-reef = Cálido, claro y abarrotado. Los corales construyen la ciudad y las olas de calor la derriban.
branch-energy = Funciona con: { $energy }
branch-energy-vents = sulfuro de las fumarolas
branch-energy-open = luz del sol
branch-energy-kelp = luz del sol y afloramiento
branch-energy-seeps = metano del lodo
branch-energy-reef = luz del sol y agua cálida
difficulty-gentle = Inicio suave
difficulty-steady = Normal
difficulty-hard = Difícil
top-glory = { $glory } de Gloria
top-glory-income = +{ $income } por estación
top-season = { $season }, año { $year }
top-settled =
    { $count ->
        [one] { $count } especie asentada
       *[other] { $count } especies asentadas
    }
top-settled-sub = { $arriving } asentándose, { $could } podrían llegar
btn-layers = Capas
btn-cutaway = Corte
btn-cutaway-to = Cortar hasta { $band }
power-cost = { $cost } de Gloria
power-needs = Necesitas { $cost } de Gloria
power-recharging =
    { $seasons ->
        [one] Vuelve en { $seasons } estación
       *[other] Vuelve en { $seasons } estaciones
    }
aim-title = { $power }
aim-click = Haz clic para usarlo aquí (-{ $cost } de Gloria)
aim-cancel = Esc cancela. Mantén Shift para seguir apuntando.
aim-place-touch = Arrastra la zona para moverla y luego toca la marca para usarlo aquí.
power-tip-click = Haz clic para apuntarlo y luego haz clic en el mar.
power-tip-tap = Toca para apuntarlo, toca el mar para colocarlo y toca la marca para usarlo.
aim-look-earth-shake = Busca: la dorsal que cruza por el medio, o un montículo pálido en el talud oeste.
aim-look-stir-currents = Busca: agua profunda junto a agua somera y soleada.
aim-look-seed-waters = Busca: agua soleada con poco hierro o sílice (Capas lo muestra).
aim-look-raise-seabed = Busca: agua profunda que quieras convertir en bajíos.
cant-do-title = Eso no se puede, mi señor
hover-zone = Zona { $x }, { $y }
hover-zone-sub = { $depth } m de profundidad, { $count } especies viven aquí
hover-click = Haz clic para ver esta zona
legend-where = Mostrando la capa { $band }
legend-low = bajo
legend-high = alto
legend-dark = oscuro
legend-full-sun = pleno sol
legend-light-note = Escala logarítmica. Las algas necesitan cerca del 1% de la luz de la superficie.
layer-off = Sin capa
layer-nitrate = Nitrato (N)
layer-iron = Hierro (Fe)
layer-silica = Sílice (Si)
layer-sulfide = Sulfuro (H2S)
layer-temperature = Temperatura
layer-light = Luz solar
layer-species = Dónde vive la especie elegida
challenge-next = Próximo desafío
challenge-progress = { $have } de { $need }
challenge-reward = +{ $reward } de Gloria
challenge-more =
    { $count ->
        [one] { $count } desafío más esperando
       *[other] { $count } desafíos más esperando
    }
tier-chip = N{ $tier }
type-producer = Productor solar
type-chemo = Quimiosintético
type-symbiont = Huésped simbionte
type-grazer = Herbívoro
type-scavenger = Carroñero
type-predator = Depredador
food-detritus = detritos (nieve marina)
food-sulfide = sulfuro
sp-scouting = Explorando: { $count } de { $needed } buenas estaciones seguidas
sp-settling = Asentándose: { $count } de { $needed } estaciones por encima de { $mvp }
sp-settling-cover = Asentándose: { $count } de { $needed } estaciones con lo suficiente para quedarse
sp-cooldown =
    { $seasons ->
        [one] Se fue por ahora. Puede volver a intentarlo en { $seasons } estación.
       *[other] Se fue por ahora. Puede volver a intentarlo en { $seasons } estaciones.
    }
sp-locked = Primero tiene que asentarse su alimento.
sp-locked-tier = Los animales grandes solo llegan a un mar donde ya se haya asentado una especie de nivel { $tier }.
sp-population = Población { $count } (necesita { $mvp } para quedarse)
sp-cover = { $times }× lo que necesita para quedarse
sp-food = Comida:
sp-food-plenty = de sobra ({ $percent } %)
sp-food-some = algo ({ $percent } %)
sp-food-scarce = escasa ({ $percent } %)
sp-eats = Come
sp-energy = { $energy } y nutrientes
sp-eaten-by = Se lo comen
sp-history = Población, últimas estaciones
sp-fact = Dato real
sp-show-map = Mostrar dónde vive
codex-title = Códice
codex-sub = Todas las especies de este mar, por nivel. Elige una para ver qué come y quién se la come.
codex-close = Cerrar
codex-count = { $settled }/{ $total }
codex-eats = alimento de la elegida
codex-eaten-by = come a la elegida
codex-pick = Elige una especie para ver sus detalles.
codex-details = Detalles en el panel lateral
drawer-zone = Zona
drawer-species = Especie
drawer-pick-zone = Haz clic en una zona del mar para ver su agua y su vida.
drawer-pick-species = Elige una especie en una zona, el registro o el códice.
zone-title = Zona { $x }, { $y }
zone-depth = { $depth } m de profundidad
zone-chip-vent = Fumarola activa
zone-chip-ice = Cubierto de hielo
zone-chip-seep = Rezumadero
zone-chip-seep-dormant = Rezumadero dormido
zone-life-count =
    { $count ->
        [one] { $count } especie
       *[other] { $count } especies
    }
zone-temp = { $temp } °C
zone-light = { $percent }% de luz
zone-light-dark = sin luz
zone-water = Agua
zone-life = Vida
zone-count = individuos
zone-cover = cobertura
chem-nitrate = Nitrato
chem-iron = Hierro
chem-silica = Sílice
chem-sulfide = Sulfuro
chem-methane = Metano
level-trace = trazas
level-low = poco
level-medium = medio
level-rich = rico
level-plenty = abundante
log-title = Registro de Tritón
log-empty = Aún no hay nada.
log-note = Tritón
log-filter-all = Todo
log-filter-life = Vida
log-filter-earth = Tierra
log-filter-seasons = Estaciones
log-filter-olympus = Olimpo
log-filter-trouble = Problemas
log-when = { $season }, año { $year }
log-show-me = Muéstramelo
log-about = Especie
log-season = Nueva estación: { $season }
log-arrived = { $species } a la vista
log-spread = { $species } encontraron un nuevo hogar
log-established = { $species } asentados
log-failed = { $species } se fueron
log-collapsed = { $species } en caída
log-recolonizing = { $species } desaparecidos
log-vent-opened = Nueva fumarola
log-seep-woken = Rezumadero despierto
log-vent-sealed = Fumarola sellada
log-vent-waning = Fumarola apagándose
log-vent-died = Fumarola fría
log-storm = Tormenta
log-heatwave = Ola de calor
log-goal = Desafío cumplido: { $title } (+{ $reward })
log-stir = Corrientes removidas
log-seed = Aguas sembradas
log-raise = Lecho marino elevado
guide-step = Consejos de Tritón, { $n } de { $total }
guide-next = Siguiente
guide-finish = Listo
guide-skip = Saltar consejos
guide-welcome-title = Bienvenido, Poseidón
guide-welcome-vents = Tu mar empieza en una fumarola cálida de la dorsal, donde las bacterias viven del sulfuro. Todo lo demás hay que atraerlo, y no puedes darle órdenes ni a un solo pez. Tú das forma al agua; la vida decide.
guide-welcome-open = Tu mar empieza en aguas abiertas y soleadas con unas pocas diatomeas. Todo lo demás hay que atraerlo, y no puedes darle órdenes ni a un solo pez. Tú das forma al agua; la vida decide.
guide-welcome-kelp = Tu mar empieza en una costa rocosa y fresca donde el kelp ha echado raíces. Todo lo demás hay que atraerlo, y no puedes darle órdenes ni a un solo pez. Tú das forma al agua; la vida decide.
guide-welcome-seeps = Tu mar empieza en un talud donde el gas se escapa del lodo y los microbios se lo comen. Todo lo demás hay que atraerlo, y no puedes darle órdenes ni a un solo pez. Tú das forma al agua; la vida decide.
guide-welcome-reef = Tu mar empieza en aguas cálidas del sur donde se han instalado los corales. Todo lo demás hay que atraerlo, y no puedes darle órdenes ni a un solo pez. Tú das forma al agua; la vida decide.
guide-power-title = Usa un poder
guide-power = Elige un poder en la barra de abajo (o pulsa su número) y haz clic en el mar. El aviso junto al cursor te dice qué hará allí y cuánto cuesta.
guide-speed-title = Deja correr el tiempo
guide-speed = La vida avanza por estaciones. Acelera el tiempo a 3x o más con los botones de arriba a la derecha.
guide-scout-title = Mira quién podría venir
guide-scout = Abre el códice, o haz clic en una especie del panel lateral, para ver qué comida necesita antes de mudarse.
guide-done-title = El mar es tuyo
guide-done = Sigue el próximo desafío, arriba a la izquierda. El registro de Tritón te cuenta lo que pasó, y Muéstramelo te lleva allí.
## Poderes nuevos: nombres, ayuda, errores, avisos

power-halcyon-days = Días alciónicos
power-spring-tide = Marea viva
power-serpentine-vent = Fumarola serpentina
power-shrug-shelf = Sacudir la plataforma
power-aeolus-winds = Vientos de Eolo
power-tritons-conch = Caracola de Tritón
power-proteus = Consultar a Proteo
power-help-halcyon-days = Días alciónicos (solo en invierno): sin tormentas en una zona de 7x7 durante una estación. En el mito, Eolo calmaba los vientos 14 días alrededor del solsticio de invierno para que su hija Alcíone, convertida en martín pescador, anidara sobre el mar. Úsalo para proteger las algas y a los recién llegados frágiles.
power-help-spring-tide = Marea viva (solo con luna nueva o llena): mezcla de marea fuerte en la plataforma poco profunda de una zona de 7x7 durante dos semanas, y un poco en aguas profundas. Con luna nueva y llena, el sol y la luna tiran en línea, y la marea solar, cerca de la mitad de la lunar, se suma. Mira la luna en la barra superior.
power-help-serpentine-vent = Fumarola serpentina: abre una fumarola fría y alcalina sin magma, donde el agua de mar reacciona con roca del manto. Da un tercio de lo que da una fumarola negra, pero nunca muere. El campo real de Lost City lleva más de 120 000 años activo, y su chimenea más grande se llama Poseidón.
power-help-shrug-shelf = Sacudir la plataforma: apunta al borde de la plataforma para lanzar un alud de lodo submarino cuesta abajo. Casi todo el detrito de ahí, y la mitad de la vida del fondo, cae a la columna vecina más profunda como comida para carroñeros. En 1929 uno frente a Terranova corrió a 60-100 km/h y cortó 12 cables transatlánticos.
power-help-aeolus-winds = Vientos de Eolo: haz clic en la mitad del mapa que debe aflorar. Durante un año el viento empuja el agua superficial mar adentro, y agua profunda y rica sube a reemplazarla, como frente a California y Perú. La otra mitad recibe menos.
power-help-tritons-conch = Caracola de Tritón: Tritón toca el sonido de un arrecife sano sobre una zona de 5x5 durante dos estaciones. Ahí, los fundadores cuentan las buenas estaciones el doble de rápido. Poner grabaciones de arrecifes sanos sobre arrecifes dañados de verdad duplicó los peces que llegaron.
power-help-proteus = Consultar a Proteo: el viejo del mar, que pastorea las focas de Poseidón, debe decir la verdad si lo sujetas mientras cambia de forma. Predice las tormentas y olas de calor de la próxima estación, las fumarolas a punto de morir y qué fundadores están a una buena estación de llegar.
err-locked = Ese poder aún no está desbloqueado
err-wrong-season = Eso solo funciona en { $season }
err-needs-spring-tide = Eso solo funciona con luna nueva o llena
err-no-slope = No hay agua más profunda al lado para que se deslice el lodo
err-vent-here = Ya hay una fumarola aquí
moon-new = Luna nueva (marea viva)
moon-waxing = Luna creciente
moon-full = Luna llena (marea viva)
moon-waning = Luna menguante
feed-halcyon = El viento amaina. En algún lugar un martín pescador hace su nido en alta mar, que no es como funcionan los martines pescadores, pero es un mito.
feed-spring-tide = El sol y la luna tiran juntos. La marea inunda la plataforma y la revuelve de arriba abajo.
feed-shrug = El borde de la plataforma cede. Un río de lodo baja atronando por la ladera y los carroñeros de abajo ponen la mesa.
feed-aeolus = Eolo abre su odre de vientos. Una costa aflorará todo el año; la otra se enfurruñará.
feed-conch = Tritón sopla la caracola. Suena a camarones pistola y peces gruñones, que para una larva significa hogar.
unlock-line-raise = Ahora el propio lecho marino es tuyo para alzarlo.
unlock-line-halcyon = A Eolo le impresiona que usaras tres poderes sin romper nada. Te presta mares de invierno en calma.
unlock-line-spring-tide = Selene ha notado cuánto revuelves. Alineará la luna para ti.
unlock-line-serpentine = Aprendiste la forma lenta de hacer una fumarola: echa agua de mar sobre roca del manto y espera.
unlock-line-shrug = Algo allá abajo quiere lodo. Puedes complacerlo.
unlock-line-aeolus = ¡Un depredador con cara! Eolo quiere ver qué pasa con más viento a favor. Te prestará el viento dominante, un año cada vez.
unlock-line-conch = Tritón desenterró su vieja caracola. Ahora que aquí viven animales, puede atraer a más con el sonido de un arrecife animado.
unlock-line-proteus = Proteo decidió que tu mar merece vigilarse. Sujétalo fuerte y te dirá el futuro.
feed-prophecy = Proteo, tras ser león, serpiente y leopardo: "{ $lines }"
prophecy-no-storms = No habrá tormentas la próxima estación.
prophecy-storms =
    { $count ->
        [one] Una tormenta la próxima estación.
       *[other] { $count } tormentas la próxima estación.
    }
prophecy-heatwave = Se acerca una ola de calor.
prophecy-vents =
    { $count ->
        [one] Una fumarola morirá antes de dos estaciones.
       *[other] { $count } fumarolas morirán antes de dos estaciones.
    }
prophecy-arrivals = Casi aquí: { $species }.
action-power-5 = Días alciónicos
action-power-6 = Marea viva
action-power-7 = Fumarola serpentina
action-power-8 = Sacudir la plataforma
action-power-9 = Vientos de Eolo
action-power-10 = Caracola de Tritón
action-power-11 = Consultar a Proteo
aim-look-halcyon-days = Busca: algas o recién llegados que una tormenta de invierno destrozaría.
aim-look-spring-tide = Busca: agua somera de plataforma, con luna nueva o llena.
aim-look-serpentine-vent = Busca: cualquier fondo profundo sin fumarola. Es débil, así que ponla cerca de algo que la necesite.
aim-look-shrug-shelf = Busca: el borde donde la plataforma cae a aguas profundas.
aim-look-aeolus-winds = Busca: la mitad del mapa que quieres rica todo el año.
aim-look-tritons-conch = Busca: la zona donde quieres que lleguen fundadores.
aim-look-proteus = Busca: donde sea. Él ve todo el mar.
log-halcyon = Días alciónicos
log-spring-tide = Marea viva
log-shrug = La plataforma se deslizó
log-aeolus = Soplan los vientos de Eolo
log-conch = Caracola de Tritón
log-power-unlocked = Poder nuevo: { $name }
log-prophecy = Proteo habla

# Endgames and whale fall
start-whalefall = Caída de ballena
tab-whalefall = Ballena
branch-whalefall = caída de ballena
branch-blurb-whalefall = Una ballena muerta en la llanura abisal. Los carroñeros la limpian, los gusanos se comen los huesos y la grasa se convierte en una fumarola diminuta.
branch-energy-whalefall = un cadáver de ballena y luego su sulfuro
branch-locked-whalefall = Asienta una ballena en cualquier partida para desbloquear este inicio.
opening-whalefall = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Una de tus ballenas se hundió hasta la llanura abisal, y los mixinos ya vienen de camino. Alimentará el fondo durante décadas si te das prisa.
guide-welcome-whalefall = Tu mar empieza en un cadáver de ballena en el fondo profundo. Primero alimenta a los carroñeros, luego a los comedores de huesos y luego a tapetes amantes del sulfuro, y un día solo quedan huesos. Antes de eso, sacude la dorsal y despierta las filtraciones.
log-whalefall = Una caída de ballena
feed-whalefall = Un cadáver de ballena ha llegado al fondo. Primero carroñeros, luego gusanos de hueso y después décadas de sulfuro.
log-whalefall-unlocked = Nuevo inicio: Caída de ballena
feed-whalefall-unlocked = Tu primera ballena se ha asentado. Desde tu próxima partida puedes empezar en una ballena hundida.
log-endgame = El Olimpo se rinde: { $title } (+{ $reward })
endgame-won = Logrado
triumph-kicker = El Olimpo se rinde
triumph-reward = +{ $reward } de Gloria
triumph-laurels = { $count } de { $total } finales logrados en este mar. Cada uno es un laurel que suma Gloria inicial a todas tus partidas futuras.
triumph-continue = Seguir reinando
menu-laurels = Laureles: { $count } (+{ $glory } de Gloria inicial)
log-laurels = Tus laureles: { $count }, que valen +{ $glory } de Gloria inicial.

species-whalefall_bacteria = Bacterias de los huesos
species-whalefall_bacteria-fact = Un esqueleto de ballena puede ser hasta un 60 % grasa. Las bacterias descomponen esa grasa y liberan sulfuro, y los huesos se convierten en una fumarola diminuta que funciona durante décadas.
species-osedax = Gusano come huesos
species-osedax-fact = Los gusanos Osedax no tienen boca ni intestino. Perforan el hueso de ballena con raíces que segregan ácido, y las hembras llevan dentro decenas de machos enanos microscópicos.
species-whalefall_amphipod = Anfípodo carroñero
species-whalefall_amphipod-fact = Los carroñeros encuentran una ballena recién hundida en pocas horas y entre todos arrancan decenas de kilos de carne al día. Los anfípodos llegan en enjambres de miles.
species-whalefall_mussel = Mejillón de ballena
species-whalefall_mussel-fact = Los pequeños mejillones Idas de los huesos de ballena son parientes cercanos de los mejillones de fumarolas y filtraciones. Las ballenas hundidas pueden haber sido los pasaderos que usaron para extenderse por el mar profundo.
species-king_crab = Centolla de las profundidades
species-king_crab-fact = Las centollas evolucionaron a partir de cangrejos ermitaños. La evolución ha convertido algo en cangrejo al menos cinco veces por separado, y los biólogos lo llaman carcinización.
species-sleeper_shark = Tiburón dormilón
species-sleeper_shark-fact = El tiburón de Groenlandia, un tiburón dormilón, nada a menos de 3 km/h y puede vivir unos 400 años. Los científicos le calcularon la edad con el radiocarbono del cristalino de sus ojos.
endgame-abyssal_hunter-title = Cazador abisal
endgame-abyssal_hunter-text = Asienta cachalotes y zifios de Cuvier, los buceadores más profundos de la Tierra.
endgame-abyssal_hunter-done = El Olimpo te cede el abismo. Un zifio de Cuvier fue registrado bajando a 2.992 metros, y otro aguantó 3 horas y 42 minutos sumergido. Zeus no aguanta la respiración ni durante sus propios discursos.
endgame-ocean_giant-title = Gigante del océano
endgame-ocean_giant-text = Asienta una gran ballena (azul o jorobada) y delfines comunes en mar abierto.
endgame-ocean_giant-done = El Olimpo te cede el mar abierto. La ballena azul es el animal más grande que se sabe que ha existido, más que cualquier dinosaurio, y come animales del tamaño de un clip. Zeus ha dejado de llamarse a sí mismo el grande.
endgame-coastal_ruler-title = Señor de la costa
endgame-coastal_ruler-text = Asienta tiburones blancos y delfines mulares en la costa.
endgame-coastal_ruler-done = El Olimpo te cede la costa. Cada delfín mular tiene un silbido propio que funciona como un nombre, y responde cuando otro delfín lo imita. Zeus sospecha que también tienen uno para él.
endgame-orca_capstone-title = Lobos del mar
endgame-orca_capstone-text = Asienta orcas mientras cada ruta (profunda, mar abierto y costa) tiene otro superdepredador asentado.
endgame-orca_capstone-done = El Olimpo se rinde. Frente a Sudáfrica, dos orcas llamadas Port y Starboard cazan tiburones blancos por el hígado, y los tiburones han huido de la zona. Zeus también ha huido de la zona.

## Worlds and saves
menu-new-game = Nueva partida
menu-new-game-sub = Ponle nombre a un mar nuevo y elige dónde empieza la vida
menu-worlds = Mundos y partidas guardadas
menu-worlds-sub = { $count ->
    [one] 1 mundo
   *[other] { $count } mundos
}
menu-back = Atrás
world-name = Nombre del mundo
world-name-placeholder = Haz clic para nombrarlo, o déjaselo al mar
world-name-default = { $start } { $n }
worlds-empty = Aún no hay mundos. Empieza uno y se guardará aquí.
worlds-missing = Ese mundo ya no está. Puede que se borrara fuera del juego.
world-card-line = Jugado { $ago } · { $count ->
    [one] 1 guardado
   *[other] { $count } guardados
}
world-detail-line = { $start } · mapa { $size } · empezado { $ago }
world-rename = Renombrar
world-rename-done = Guardar nombre
world-rename-cancel = Cancelar
world-play = Jugar desde el guardado más reciente
world-delete = Borrar mundo
world-delete-confirm = Haz clic otra vez para borrarlo para siempre
world-saves = Guardados
world-no-saves = No hay guardados en este mundo.
save-kind-auto = Autoguardado
save-kind-quick = Guardado rápido
save-kind-manual = Guardado
save-row-line = Guardado { $ago } · { $glory } de Gloria
save-load = Cargar
save-delete-confirm = ¿Borrar?
delete-failed = No se pudo borrar: { $error }
save-no-world = Este mar no se guarda en disco, así que no se puede guardar.
autosave-failed-title = Falló el autoguardado
time-just-now = justo ahora
time-minutes-ago = { $n ->
    [one] hace 1 minuto
   *[other] hace { $n } minutos
}
time-hours-ago = { $n ->
    [one] hace 1 hora
   *[other] hace { $n } horas
}
time-days-ago = { $n ->
    [one] hace 1 día
   *[other] hace { $n } días
}
settings-autosave-every = { $minutes ->
    [one] Cada minuto
   *[other] Cada { $minutes } minutos
}
game-menu-unsaved = Mar sin guardar
game-menu-resume = Continuar
game-menu-save = Guardar partida
game-menu-quit = Guardar y volver al título
game-menu-quit-unsaved = Volver al título
game-menu-quit-anyway = Salir sin guardar
game-menu-load = Cargar un guardado
## Momentos clave: el juego se pausa y la cámara vuela hacia las grandes primicias.
settings-tab-moments = Momentos clave
settings-moments-intro = Cuando algo grande pasa por primera vez, el juego se pausa y la cámara vuela hasta allí para que no te lo pierdas.
settings-moments-enabled = Pausar en momentos clave
settings-moments-zoom = Llevar la cámara allí
settings-moments-new-tier = Primera llegada a un nivel nuevo
settings-moments-tier-settled = La primera especie de un nivel se asienta
settings-moments-first-whale = Tu primera ballena
settings-moments-apex = Llega un animal que pide un final
settings-moments-whale-fall = Tu primera caída de ballena
settings-moments-challenge = Un desafío cumplido
settings-moments-power = Un poder nuevo está listo
settings-moments-every-species = Cada especie nueva (frecuente)
moment-badge = Momento clave · en pausa
moment-tier = Nivel { $tier }
moment-new-tier = Llega un nivel nuevo
moment-tier-settled = El nivel { $tier } echa raíces
moment-first-whale = ¡Tu primera ballena!
moment-apex = Un campeón para el Olimpo
moment-whale-fall = Tu primera caída de ballena
moment-challenge = El Olimpo se fija
moment-power = Despierta un poder nuevo
moment-species = Una especie nueva
moment-carry-on = Continuar
moment-settings = Ajustes de momentos clave

# Achievements
ach-unlocked = Logro desbloqueado
ach-open = Logros
ach-title = Logros
ach-count = { $have } de { $total } conseguidos, en todos tus mundos
ach-hidden = Sigue jugando para descubrirlo.
ach-first_settler-title = Algo se quedó
ach-first_settler-text = Asienta tu primera especie.
ach-first_challenge-title = El Olimpo toma nota
ach-first_challenge-text = Completa uno de los desafíos del Olimpo.
ach-first_power-title = Tridente mojado
ach-first_power-text = Usa un poder.
ach-all_powers-title = Arsenal completo
ach-all_powers-text = Desbloquea todos los poderes en una partida.
ach-tier_2-title = Herbívoros
ach-tier_2-text = Asienta un animal de nivel 2.
ach-tier_3-title = Cazadores
ach-tier_3-text = Asienta un depredador de nivel 3.
ach-tier_4-title = Pez gordo
ach-tier_4-text = Asienta un animal de nivel 4.
ach-tier_5-title = Despiertan los gigantes
ach-tier_5-text = Asienta un animal de nivel 5.
ach-tier_6-title = En la cima
ach-tier_6-text = Asienta un animal de nivel 6.
ach-vents_tier_3-title = Fuego bajo el mar
ach-vents_tier_3-text = Llega al nivel 3 en una partida empezada en las fumarolas.
ach-seeps_tier_3-title = Consuelo frío
ach-seeps_tier_3-text = Llega al nivel 3 en una partida empezada en las filtraciones frías.
ach-ocean_tier_3-title = Azul infinito
ach-ocean_tier_3-text = Llega al nivel 3 en una partida empezada en mar abierto.
ach-kelp_tier_3-title = Guardián del bosque
ach-kelp_tier_3-text = Llega al nivel 3 en una partida empezada en el bosque de kelp.
ach-reef_tier_3-title = Constructor de arrecifes
ach-reef_tier_3-text = Llega al nivel 3 en una partida empezada en el arrecife de coral.
ach-whalefall_osedax-title = Comedores de huesos
ach-whalefall_osedax-text = Asienta gusanos Osedax en una partida empezada en una caída de ballena.
ach-species_25-title = Cuaderno de campo
ach-species_25-text = Asienta 25 especies distintas entre todas tus partidas.
ach-species_all-title = Códice completo
ach-species_all-text = Asienta cada especie al menos una vez.
ach-settled_15-title = Aguas concurridas
ach-settled_15-text = Ten 15 especies asentadas a la vez.
ach-settled_30-title = Rebosante
ach-settled_30-text = Ten 30 especies asentadas a la vez.
ach-year_10-title = Una década en el mar
ach-year_10-text = Llega al año 10 en un mundo.
ach-year_50-title = Medio siglo
ach-year_50-text = Llega al año 50 en un mundo.
ach-endgame_abyssal_hunter-title = Señor de las profundidades
ach-endgame_abyssal_hunter-text = Gana el final Cazador abisal.
ach-endgame_ocean_giant-title = Señor de alta mar
ach-endgame_ocean_giant-text = Gana el final Gigante del océano.
ach-endgame_coastal_ruler-title = Señor del litoral
ach-endgame_coastal_ruler-text = Gana el final Señor de la costa.
ach-endgame_orca_capstone-title = El mar de las orcas
ach-endgame_orca_capstone-text = Gana el final Lobos del mar.
ach-all_laurels-title = Coronado de laureles
ach-all_laurels-text = Gana todos los finales.
ach-sea_bunny-title = A saltitos
ach-sea_bunny-text = Asienta el conejito de mar.
ach-whale_fall_seen-title = Un regalo de arriba
ach-whale_fall_seen-text = Ve un cadáver de ballena llegar al fondo marino.
ach-seep_woken-title = Despierta la filtración
ach-seep_woken-text = Despierta una filtración fría con Terremoto.
ach-vents_5-title = Anillo de fuego
ach-vents_5-text = Ten cinco fumarolas abiertas a la vez.
ach-comeback-title = Segunda oportunidad
ach-comeback-text = Haz que una especie que desapareció vuelva y se asiente de nuevo.
ach-prophecy-title = Sujétalo fuerte
ach-prophecy-text = Escucha una profecía de Proteo.
ach-all_challenges-title = El Olimpo se queda sin ideas
ach-all_challenges-text = Completa todos los desafíos de tu inicio en una partida.

## Photo mode

action-photo-mode = Modo foto
action-take-photo = Hacer una foto
photo-title = Modo foto
photo-hint = { $pan } para moverte, { $updown } para subir y bajar, Mayús para ir más rápido. Arrastra con el botón derecho para mirar, usa la rueda para deslizarte. Haz clic en el mar para enfocar. { $key } oculta este panel.
photo-filter = Filtro
photo-filter-natural = Natural
photo-filter-vivid = Vivo
photo-filter-warm = Cálido
photo-filter-cool = Frío
photo-filter-noir = Noir
photo-filter-faded = Desvaído
photo-filter-abyss = Abismo
photo-filter-glow = Resplandor
photo-blur = Profundidad de campo
photo-blur-off = No
photo-blur-soft = Suave
photo-blur-strong = Fuerte
photo-focus = Enfoque
photo-focus-value = { $n }
photo-clarity = Claridad del agua
photo-clarity-clear = Sin niebla
photo-percent = { $percent } %
photo-brightness = Brillo
photo-stops = { $n } EV
photo-fov = Campo de visión
photo-degrees = { $n }°
photo-tilt = Inclinación
photo-take = Hacer foto
photo-open-folder = Abrir carpeta
photo-reset = Restablecer
photo-exit = Salir
photo-saved = Guardada: { $name }
photo-save-failed = No se pudo guardar la foto: { $error }
photo-open-failed = No se pudo abrir la carpeta: { $error }
# Visiting gods and pranks
god-poseidon = Poseidón
god-zeus = Zeus
god-hades = Hades
god-helios = Helios
god-selene = Selene
god-demeter = Deméter
god-hephaestus = Hefesto
god-aeolus = Eolo
god-proteus = Proteo
god-athena = Atenea
god-hermes = Hermes
god-aphrodite = Afrodita
god-apollo = Apolo
log-god-visits = { $god } se pasa por aquí
feed-visit-zeus = Zeus ha llegado montado en su tormenta para verte fracasar. Ha traído algo de picar.
feed-visit-hades = Hades ha subido del piso de abajo para quejarse del ruido. Y para ver si le ha llegado correo.
feed-visit-helios = Helios ha aparcado su carro sobre el agua más cálida y está admirando su reflejo.
feed-visit-selene = Selene ha salido con la luna llena y ha decidido que todo el mar está actuando para ella.
feed-visit-demeter = Deméter ha venido a inspeccionar tu jardín. Ha traído su propio trigo, para comparar.
feed-visit-hephaestus = Hefesto ha notado cómo se agrietaba el fondo y viene a ver quién toca su fragua.
feed-visit-aeolus = Eolo oyó que alguien jugaba con sus vientos y bajó con su odre a comprobar que no faltaba ninguno. Faltan dos.
feed-visit-proteus = Proteo ha salido a contar sus focas, como cada mediodía. Ya ha perdido la cuenta.
feed-visit-athena = Atenea ha venido con su lechuza a ver cuál de tus criaturas es la lista. Sospecha que es ella.
feed-visit-hermes = Hermes llegó antes de que nadie lo viera salir, y quiere que todo el mundo lo sepa.
feed-visit-aphrodite = Afrodita ha surgido de la espuma para elegir a la criatura más bonita de tu mar. Ella es la jueza y la favorita.
feed-visit-apollo = Apolo ha bajado con su lira para dar un concierto. Nadie ha pedido un concierto.
log-god-left = { $god } se ha ido a casa
feed-god-left = { $god } se aburrió y se fue. Esta vez nadie le gastó una broma.
log-prank-ready = { $species } trama algo
feed-prank-ready = { $species } está tramando algo a espaldas de { $god }. Tócalo para darle el visto bueno.
prank-scheming = Tramando...
prank-okay = Dar el visto bueno
prank-psst = Psst. Adelante.
log-prank = { $species } le gastó una broma a { $god } (+{ $glory })
feed-prank-again = { $species } ha vuelto a hacerlo. A { $god } no le hace ninguna gracia.
prophecy-visitors = Vendrán de visita: { $gods }.
codex-pranks-tab = Libro de bromas
codex-pranks-vs = contra
codex-pranks-sub = Todas las bromas que tus criaturas han gastado al Olimpo, en cualquier partida.
codex-pranks-locked = Aún no. { $species } tiene que vivir cerca de { $god } durante una visita.
god-when-zeus = Baja con las tormentas.
god-when-hades = Sube cuando cae una ballena o muere una fuente.
god-when-helios = Viene en verano y con las olas de calor.
god-when-selene = A veces viene con la luna llena.
god-when-demeter = Viene en invierno a juzgar tu jardín.
god-when-hephaestus = Viene cuando se agrieta el fondo marino.
god-when-aeolus = Viene cuando alguien juega con los vientos o las corrientes.
god-when-proteus = Viene cuando consultas a Proteo o cuando se asientan las focas.
god-when-athena = Viene en otoño o cuando se asienta una criatura lista.
god-when-hermes = Viene en primavera o cuando se asienta un cazador veloz.
god-when-aphrodite = Viene en primavera o cuando se asienta una criatura bonita.
god-when-apollo = Viene en verano, con la caracola o cuando se asienta un cantante.
prank-otter_bolt-line = Buen yunque, Zeus.
prank-otter_bolt = La nutria marina abrió un erizo golpeándolo contra el rayo de Zeus y luego se guardó el rayo bajo el brazo para después. Las nutrias marinas de verdad usan piedras como herramientas y guardan su favorita en un pliegue de piel bajo la axila.
prank-cucumber_guts-line = Zeus lo tocó. Le disparó las tripas.
prank-cucumber_guts = Zeus tocó al pepino de mar y se llevó sus tripas en la cara. Algunos pepinos de mar expulsan sus propios órganos para distraer a un atacante y luego los regeneran. Unos peces llamados peces perla viven incluso dentro de su trasero.
prank-krill_scales-line = Olimpo: 0. Kril: cientos de millones de toneladas.
prank-krill_scales = Tritón puso el Olimpo en un plato de la balanza y un enjambre de kril en el otro. El Olimpo subió. Todo el kril antártico junto pesa unos 500 millones de toneladas, lo que lo convierte en uno de los animales más abundantes del planeta.
prank-sperm_whale_click-line = CLIC.
prank-sperm_whale_click = Zeus tronó. El cachalote respondió con un solo clic, y Zeus comprobó si se había quedado sordo. Los clics del cachalote pueden llegar a 236 decibelios bajo el agua, el sonido más fuerte que hace cualquier animal.
prank-hagfish_slime-line = Las tres cabezas, Cerbero.
prank-hagfish_slime = El mixino llenó de baba a Cerbero. Las tres cabezas. La baba del mixino se hincha hasta 10 000 veces su tamaño en menos de medio segundo, y el mixino se hace un nudo para quitársela.
prank-osedax_mail-line = Perdona, nos comimos tu correo.
prank-osedax_mail = Los gusanos de los huesos se comieron la ballena de Hades antes de que pudiera abrirla. Los gusanos Osedax no tienen boca ni intestino: hunden raíces en el hueso y dejan que las bacterias de su interior lo digieran.
prank-lanternfish_glow-line = ¿Quién necesita el sol?
prank-lanternfish_glow = Al anochecer subieron los peces linterna e iluminaron todo el mar sin ayuda de Helios. Unos tres de cada cuatro animales del océano abierto pueden producir su propia luz, y las capas de peces linterna y otros animalitos son tan densas que los primeros sonares las confundieron con un falso fondo.
prank-copepod_snub-line = Bájale, Selene. Nos vamos.
prank-copepod_snub = Selene salió llena y brillante para su gran noche, y los copépodos se hundieron hasta perderse de vista, dejándola brillar sobre un mar vacío. En el oscuro invierno ártico, los copépodos y otros animalitos marcan sus subidas y bajadas por la luna, y cuando está llena todo el enjambre baja unos 50 metros para esconderse de los peces que cazan a la luz de la luna.
prank-leatherback_fans-line = Ñam. Tu club de fans.
prank-leatherback_fans = La tortuga laúd se comió el club de fans de medusas lunares de Selene, una por una. Las tortugas laúd viven casi solo de medusas, y su garganta está cubierta de púas que apuntan hacia atrás para que nada se escape.
prank-coral_party-line = Vale, esta SÍ es por ti.
prank-coral_party = Los corales montaron una fiesta de desove bajo la luna llena, y por una vez sí era por Selene. Muchos corales de arrecife sueltan sus huevos y su esperma en las mismas pocas noches después de una luna llena.
prank-kelp_wheat-line = Superé a tu trigo. Dos veces.
prank-kelp_wheat = El kelp gigante creció más que el trigo premiado de Deméter mientras ella miraba. El kelp gigante puede crecer unos 60 cm en un solo día.
prank-tubeworm_farm-line = Sin sol. Sin boca. Gran cosecha.
prank-tubeworm_farm = El gusano tubícola gigante le enseñó a Deméter su granja: sin sol, sin tierra y sin boca siquiera. Estos gusanos no tienen intestino; las bacterias de su interior fabrican comida con las sustancias químicas de la fuente.
prank-yeti_dance-line = Gracias por el calor, jefe.
prank-yeti_dance = El cangrejo yeti bailó sobre la "fuga de la fragua" de Hefesto, agitando sus pinzas peludas para cultivar las bacterias que lleva en ellas. Algunos cangrejos yeti agitan de verdad los brazos sobre las fuentes para alimentar a las bacterias que luego se comen.
prank-pompeii_bath-line = Qué baño tan rico.
prank-pompeii_bath = El gusano de Pompeya se tumbó en un agua que a Hefesto le parece demasiado caliente para trabajar. Su cola descansa en agua de hasta 50 °C mientras su cabeza plumosa asoma a un agua de unos 22 °C.
prank-shrimp_spark-line = ¿Hace calor aquí o soy yo?
prank-shrimp_spark = El camarón pistola chasqueó la pinza ante Helios y soltó un destello propio. El chasquido dispara un chorro tan rápido que forma una burbuja, y al colapsar se calienta a unos 4700 °C durante un instante, cerca de la temperatura de la superficie del sol.
prank-diatom_breath-line = Respira hondo. De nada.
prank-diatom_breath = Eolo presumía de que cada respiración de la Tierra es su aire. Las diatomeas le recordaron que fabrican cerca de una quinta parte del oxígeno del planeta, dentro de conchas de vidrio que se construyen ellas mismas.
prank-salp_jet-line = ¿Quién necesita viento?
prank-salp_jet = Eolo se ofreció a llevar a las salpas con sus vientos. Salieron disparadas sin él, bombeando agua por sus cuerpos en forma de barril. Las salpas se mueven de verdad a reacción, y se clonan en cadenas tan deprisa que un enjambre se extiende kilómetros en pocas semanas.
prank-seal_count-line = 49, 50, 50, 49...
prank-seal_count = Las focas comunes se movían cada vez que Proteo las contaba, así que volvió a perder la cuenta. En el mito, cuenta sus focas cada mediodía. Las focas comunes de verdad pueden seguir a un pez sintiendo con los bigotes los remolinos que deja en el agua, incluso con los ojos tapados.
prank-elephant_dive-line = Vuelvo en dos horas.
prank-elephant_dive = Un elefante marino se sumergió durante el recuento y estuvo abajo casi dos horas. Proteo lo dio por perdido y luego lo volvió a encontrar. Los elefantes marinos bajan a más de 1500 metros y pueden aguantar la respiración cerca de dos horas.
prank-pearlfish_home-line = De verdad que no quieres saberlo.
prank-pearlfish_home = Proteo, que puede convertirse en cualquier cosa, le preguntó al pez perla dónde vive. Se lo enseñó: dentro de un pepino de mar, por la puerta de atrás. Algunas especies de pez perla hasta mordisquean las entrañas de su anfitrión desde ahí dentro.
prank-octopus_jar-line = Seis brazos libres. Supera eso, lechuza.
prank-octopus_jar = El pulpo le ganó a la lechuza de Atenea en un concurso de abrir tarros y aún le sobraban seis brazos. Cerca de dos tercios de las neuronas de un pulpo están en sus brazos, que pueden saborear y tantear por su cuenta.
prank-squid_stare-line = ¿Un duelo de miradas? Vale.
prank-squid_stare = La lechuza de Atenea, famosa por sus ojazos, perdió un duelo de miradas contra el calamar gigante. Sus ojos pueden medir unos 27 cm de ancho: los más grandes de cualquier animal, junto con los del calamar colosal.
prank-dolphin_names-line = Eh, señora de la lechuza.
prank-dolphin_names = Los delfines se llamaron por su nombre toda la tarde y a Atenea la llamaron «la señora de la lechuza». Los delfines mulares inventan su propio silbido firma y responden cuando otro delfín lo imita, casi como un nombre.
prank-tuna_fins-line = Nos vemos en la meta.
prank-tuna_fins = Hermes retó al atún rojo a una carrera. El atún plegó las aletas en unas ranuras de su cuerpo y lo dejó atrás. El atún rojo esconde las aletas para reducir el rozamiento y mantiene sus músculos más calientes que el mar que lo rodea.
prank-mako_speed-line = ¿Revancha? No, gracias.
prank-mako_speed = El marrajo le dijo a Hermes que va a 70 km/h, y Hermes se rindió sin intentarlo. Cuando por fin los científicos midieron un marrajo directamente, su arrancada más rápida fue de unos 18 km/h. Hermes quiere la revancha. El marrajo la ha rechazado.
prank-swordfish_eyes-line = Te veo venir.
prank-swordfish_eyes = Hermes intentó colarse junto al pez espada en el agua fría y oscura. Lo vio sin problema: el pez espada tiene un órgano especial que calienta sus ojos y su cerebro de 10 a 15 °C por encima del agua que lo rodea, para que la vista siga el ritmo de presas rápidas.
prank-parrotfish_sand-line = ¿Tu playa? La hice yo.
prank-parrotfish_sand = Afrodita se tumbó en su playa blanca. El pez loro le explicó de dónde salía la arena. Los peces loro arrancan trozos de roca de coral, los muelen y los expulsan como arena: uno grande puede producir cientos de kilos al año.
prank-bunny_ears-line = Son para oler.
prank-bunny_ears = El conejito de mar ganó el concurso de belleza de Afrodita, contra Afrodita. Sus orejas de conejo son rinóforos que huelen el agua, y su pelaje esponjoso está cubierto de varillas diminutas.
prank-orca_hat-line = Se llama moda, búscalo.
prank-orca_hat = La orca se presentó en la fiesta de Afrodita con un salmón muerto como sombrero, y toda la manada la copió. En 1987 las orcas de Puget Sound llevaron salmones en la cabeza durante semanas, y en 2024 una volvió a ponerlo de moda.
prank-humpback_charts-line = Número uno en todos los océanos.
prank-humpback_charts = La nueva canción de Apolo duró una semana. La de las jorobadas sigue sonando en todo el océano. Las canciones de las ballenas jorobadas pasan de una población a otra a través de cuencas oceánicas enteras, como un éxito de la radio.
prank-sea_lion_beat-line = Vas a destiempo, Apolo.
prank-sea_lion_beat = El león marino movió la cabeza al son de la lira de Apolo y llevó el ritmo mejor que su batería. Una leona marina de California llamada Ronan aprendió a mover la cabeza al compás de la música, incluso con canciones que nunca había oído.
prank-ice_worm_fire-line = Ahora tu fuego es de hielo.
prank-ice_worm_fire = El gusano de hielo le enseñó a Hefesto su casa: hielo que arde. Los gusanos de hielo excavan en hidrato de metano en el fondo marino, un hielo que atrapa tan bien el metano que se le puede prender fuego.
log-meddle-coming = { $god } trama su venganza
feed-meddle-coming-zeus = Zeus está harto de tus criaturas. Se guarda un rayo para su hogar. Una ofrenda podría calmarlo.
feed-meddle-coming-hades = Hades vuelve a quejarse del ruido y mira de reojo la zona de los bromistas. Una ofrenda podría calmarlo.
feed-meddle-coming-helios = Helios conduce su carro muy bajo sobre la zona de los bromistas, a propósito. Una ofrenda podría calmarlo.
feed-meddle-coming-selene = Selene tira de las mareas con cara de pocos amigos. Una ofrenda podría calmarla.
feed-meddle-coming-demeter = Deméter se ha quedado muy callada y el agua junto a los bromistas empieza a enfriarse. Una ofrenda podría calmarla.
feed-meddle-coming-hephaestus = Hefesto afila su martillo y pregunta dónde viven exactamente tus criaturas. Una ofrenda podría calmarlo.
feed-meddle-coming-aeolus = Eolo está atando su odre de vientos sobre el hogar de los bromistas. Una ofrenda podría calmarlo.
feed-meddle-coming-proteus = Proteo ha dejado de contar focas y ha empezado a mirar el lodo de tu plataforma. Una ofrenda podría calmarlo.
feed-meddle-coming-athena = Atenea está escribiendo una lección larguísima para tus criaturas. Una ofrenda podría calmarla.
feed-meddle-coming-hermes = Hermes da vueltas alrededor del hogar de los bromistas, cada vez más rápido. Una ofrenda podría calmarlo.
feed-meddle-coming-aphrodite = Afrodita se empolva la nariz sobre el hogar de los bromistas, enfadada. Una ofrenda podría calmarla.
feed-meddle-coming-apollo = Apolo está afinando para un concierto justo encima de los bromistas, con los focos a tope. Una ofrenda podría calmarlo.
log-meddle = { $god } se entrometió
feed-meddle-zeus = Zeus lanzó su rayo al mar. Los rayos rompen el nitrógeno del aire y la lluvia lo arrastra como nitrato: acaba de abonar tu plancton.
feed-meddle-hades = Hades arrastró los restos a la deriva hasta el fondo. Es nieve marina con prisa: gran parte del fondo profundo vive de restos que caen desde arriba.
feed-meddle-helios = Helios aparcó su carro muy bajo sobre los bromistas y el agua de superficie está más cálida durante una estación. El agua cálida guarda menos oxígeno, y eso no le gusta a nadie.
feed-meddle-selene = Selene tiró de la marea con fuerza. Las mareas fuertes remueven el agua y suben nutrientes desde abajo. Así que gracias, Selene.
feed-meddle-demeter = Deméter se puso de luto y el agua sobre los bromistas se enfrió durante una estación. El agua fría guarda más oxígeno, así que los peces no se quejan.
feed-meddle-hephaestus = Hefesto golpeó el lecho marino con su martillo y lo abrió. Tras las erupciones submarinas reales aparecen fuentes nuevas, y los gusanos tubícolas llegan en un par de años.
feed-meddle-aeolus = Eolo cerró su odre de vientos sobre los bromistas. Nada de tormentas en una estación. Las tormentas suben nutrientes desde abajo, así que el agua quieta pasa un poco de hambre.
feed-meddle-proteus = Proteo se convirtió en un alud de lodo y bajó por el talud. Es una corriente de turbidez real: arrastra lodo y comida de la plataforma hasta el fondo profundo, donde los carroñeros están encantados.
feed-meddle-athena = Atenea dio una lección tan fría que el agua sobre los bromistas se enfrió durante una estación. El agua fría guarda más oxígeno, así que los peces algo aprendieron.
feed-meddle-hermes = Hermes corrió alrededor de los bromistas tan rápido que levantó viento. El viento aparta el agua de la superficie y sube agua profunda a ocupar su lugar, con nutrientes: afloramiento gratis.
feed-meddle-aphrodite = Afrodita se empolvó la nariz sobre los bromistas. El polvo del desierto de verdad vuela hasta el mar y es rico en hierro, así que el plancton está encantado.
feed-meddle-apollo = Apolo subió los focos sobre los bromistas, y el agua de la superficie está más caliente durante una estación. El agua caliente guarda menos oxígeno. El público se fue.
log-offering = Ofrenda a { $god } (-{ $glory })
feed-offering = Poseidón envió a { $god } una ofrenda de { $glory } de Gloria. Todo perdonado. Por ahora.
prophecy-meddle = { $god } trama su venganza.
meddle-brewing = Se acerca la venganza de { $god }
meddle-line-zeus = ¡Toma ESO! Espera, ¿eso es abono?
meddle-line-hades = Para abajo. Todo.
meddle-line-helios = ¿Mucho calor? Mejor.
meddle-line-selene = Flujo y reflujo, querido. Sobre todo flujo.
meddle-line-demeter = Para vosotros no hay cosecha.
meddle-line-hephaestus = ¿QUIÉN HA TOCADO MI FRAGUA?
meddle-line-aeolus = Ni un soplo para vosotros.
meddle-line-proteus = Ahora soy un alud.
meddle-line-athena = Atención. Esto entra en el examen.
meddle-line-hermes = ¡A que no me pillas!
meddle-line-aphrodite = Un poco de polvo no le hace daño a nadie.
meddle-line-apollo = ¡Esta va por los bromistas!
meddle-desc-zeus = Venganza: rayos y tormenta sobre el hogar de los bromistas. Los rayos crean nitrato, así que puede salirle el tiro por la culata.
meddle-desc-hades = Venganza: arrastra los restos a la deriva hasta el fondo. A los carroñeros de allí no les importará.
meddle-desc-helios = Venganza: calienta el agua de superficie sobre los bromistas durante una estación.
meddle-desc-selene = Venganza: una marea viva que remueve el agua. El agua removida sube nutrientes.
meddle-desc-demeter = Venganza: enfría el agua de superficie sobre los bromistas durante una estación.
meddle-desc-hephaestus = Venganza: un martillazo que levanta el lecho marino. Algo podría abrirse.
meddle-desc-aeolus = Venganza: nada de tormentas sobre el hogar de los bromistas durante una estación. El agua quieta sube menos nutrientes.
meddle-desc-proteus = Venganza: el lodo se desliza talud abajo. El fondo profundo se da un festín.
meddle-desc-athena = Venganza: enfría el agua de la superficie sobre los bromistas durante una estación.
meddle-desc-hermes = Venganza: un torbellino sobre los bromistas. El viento sube agua profunda, así que le puede salir el tiro por la culata.
meddle-desc-aphrodite = Venganza: una nube de polvo sobre los bromistas. El polvo lleva hierro, así que le puede salir el tiro por la culata.
meddle-desc-apollo = Venganza: focos que calientan el agua de la superficie sobre los bromistas durante una estación.
olympus-calm = { $god } está en calma. Sin rencor, sin planes.
olympus-grudge = { $god } guarda rencor: { $pct } %. Al 100 % se vengará.
olympus-plotting = ¡{ $god } trama su venganza!
olympus-offer = Ofrecer { $glory } de Gloria
olympus-offer-short = Faltan { $glory } de Gloria
goal-first_prank-title = Psst
goal-first_prank-text = Da permiso a una criatura que trama algo para gastar una broma a un dios de visita.
goal-first_prank-done = Tu primera broma a Olimpo. Zeus dice que la vio venir. No la vio venir.
goal-peace_offering-title = Ofrenda de paz
goal-peace_offering-text = Calma a un dios enfadado con una ofrenda de Gloria.
goal-peace_offering-done = La ofrenda fue aceptada. El dios está en calma, las criaturas se aburren y Anfitrite dice que esto se llama diplomacia.
goal-prank_war-title = Guerra de bromas
goal-prank_war-text = Gasta ocho bromas a los dioses en una partida.
goal-prank_war-done = Ocho bromas. Olimpo ya revisa debajo de sus carros antes de subir.
ach-first_prank-title = Psst
ach-first_prank-text = Da permiso a una criatura para gastar una broma a un dios.
ach-pranks_ten-title = Reincidentes
ach-pranks_ten-text = Gasta diez bromas distintas, sumando todas las partidas.
ach-pranks_all-title = El Libro de bromas completo
ach-pranks_all-text = Gasta todas las bromas del Libro de bromas.
ach-prank_every_god-title = Nadie está a salvo
ach-prank_every_god-text = Gasta una broma a cada dios que se pueda, sumando todas las partidas.
ach-meddled-title = Revancha
ach-meddled-text = Deja que el rencor de un dios se desborde en una intromisión.
ach-offering-title = Ofrenda de paz
ach-offering-text = Calma a un dios enfadado con una ofrenda.
## Accessibility
settings-tab-access = Accesibilidad
access-palette = Colores
access-palette-standard = Estándar
access-palette-safe = Apta para daltonismo
access-captions = Subtítulos de sonidos
access-reduce-motion = Reducir movimiento
access-high-contrast = Interfaz de alto contraste
access-note = La paleta apta para daltonismo cambia las capas del mapa, los colores de los eventos del registro y los estados de las especies. Reducir movimiento lleva la cámara a los momentos clave al instante, sin deslizarse. El tamaño de la interfaz está en la página Pantalla.
caption-arrived = Toque de caracola: llega una especie nueva
caption-settled = Campanilla clara: una especie se asienta
caption-left = Notas descendentes: una especie se va
caption-goal = Fanfarria del Olimpo
caption-rumble = El fondo marino retumba
caption-swirl = El agua se arremolina
caption-sparkle = Un destello brillante
caption-call-humpback = Canto de ballena jorobada, a lo lejos
caption-call-minke = El «boing» de un rorcual aliblanco, a lo lejos
caption-call-gray = Llamadas de ballena gris, a lo lejos
caption-call-blue = El gemido grave de una ballena azul
caption-call-bowhead = Los gritos ascendentes y descendentes de una ballena de Groenlandia
caption-call-toadfish = Un pez sapo zumba
caption-call-grouper = Un mero retumba
caption-call-other = Una llamada lejana
caption-life-crackle = El fondo empieza a crepitar con gambas y cangrejos
caption-life-fish = Los peces empiezan a gruñir y tamborilear
caption-life-vent = El campo de fumarolas borbotea
caption-life-school = Pasan bancos de peces
caption-life-otter = Una nutria marina rompe una concha
caption-life-seal = Las focas ladran
caption-life-dolphin = Los delfines silban
caption-life-sperm = Chasquidos de cachalote
caption-life-orca = Las orcas llaman
caption-life-beluga = Las belugas silban y gorjean
caption-music-calm = Suena una música tranquila
caption-music-trouble = Música inquieta: algo va mal
# Crash reports and play statistics
settings-tab-privacy = Privacidad
settings-tab-mods = Mods
consent-title = ¿Nos ayudas a mejorar Sea Keeper?
consent-intro = Si quieres, el juego puede enviar un informe cuando se cierre por un error, y algunos datos anónimos sobre tus partidas, como cuánto tarda en llegar cada nivel. Nunca tu nombre, tus archivos ni nada que escribas.
consent-crash = Enviar informes de errores
consent-crash-desc = Qué falló, la versión del juego, tu sistema y tu tarjeta gráfica. Ayuda a arreglar fallos en equipos que no puedo probar.
consent-analytics = Compartir estadísticas anónimas
consent-analytics-desc = Qué inicio eliges, cuándo llega cada nivel, qué poderes usas y dónde lo dejas. Con un id aleatorio que no te identifica.
consent-yes = Sí
consent-no = No
consent-note = Elijas lo que elijas, siempre se guarda un registro de errores en este equipo para los informes de fallos. Puedes cambiarlo cuando quieras en Ajustes, en Privacidad.
consent-no-thanks = No, gracias
consent-continue = Continuar
privacy-intro = No se envía nada a menos que lo actives aquí.
privacy-crash = Enviar informes de errores
privacy-crash-desc = Cuando el juego falla: qué salió mal, la versión del juego, tu sistema y tu tarjeta gráfica. Siempre se guarda una copia en este equipo.
privacy-analytics = Compartir estadísticas anónimas
privacy-analytics-desc = Qué inicio eliges, cuándo llega cada nivel, qué poderes usas y dónde dejas de jugar. Se envía con un id aleatorio, nunca tu nombre ni tus archivos.
privacy-not-set-up = No disponible en esta copia del juego
privacy-open-folder = Abrir carpeta de registros
privacy-reset-id = Crear un id aleatorio nuevo
privacy-crash-where = Los registros de errores se guardan en:
crash-notice = Sea Keeper se cerró inesperadamente la última vez. Se guardó un registro del error en { $path }. Adjúntalo a un informe de fallo, por favor.
## Updates: Settings > General, and the card on the title screen
settings-general-updates = Buscar actualizaciones
update-version = Versión { $version }
update-check-now = Buscar ahora
update-status-off = La búsqueda de actualizaciones está desactivada.
update-status-store = Las actualizaciones llegan desde la tienda donde instalaste el juego.
update-status-checking = Buscando actualizaciones…
update-status-latest = Tienes la versión más reciente.
update-status-available = Ya salió la versión { $version }.
update-status-downloading = Descargando la versión { $version }…
update-status-ready = La versión { $version } está descargada.
update-status-installing = Instalando la versión { $version }…
update-status-failed = No se pudo buscar actualizaciones.
update-available-title = Ya salió Sea Keeper { $version }
update-available-body = Tienes la { $current }. ¿La descargas ahora? No se instala nada hasta que lo digas.
update-available-manual = Tienes la { $current }. Consigue la nueva versión en la página de descargas.
update-download = Descargar
update-whats-new = Novedades
update-later = Más tarde
update-skip = Omitir esta versión
update-download-page = Página de descargas
update-downloading-title = Descargando Sea Keeper { $version }
update-progress = { $done } de { $total } MB
update-cancel = Cancelar
update-ready-title = Sea Keeper { $version } está listo
update-ready-body = La descarga se verificó. Sea Keeper se cerrará, instalará la actualización y volverá a abrirse.
update-note-windows = Windows pedirá permiso para hacer cambios.
update-note-linux = El sistema te pedirá tu contraseña.
update-install = Instalar y reiniciar
update-installing-title = Instalando Sea Keeper { $version }…
update-installing-body = Sigue las indicaciones del sistema.
update-manual-title = Un paso más
update-manual-dmg = Abre la imagen de disco y arrastra Sea Keeper a Aplicaciones para reemplazar la versión anterior. Luego vuelve a abrirlo.
update-manual-command = Para terminar, ejecuta esto en una terminal y vuelve a abrir Sea Keeper:
update-open-dmg = Abrir imagen de disco
update-open-folder = Abrir carpeta
update-failed-title = La actualización no funcionó
update-failed-network = No se pudo conectar con GitHub. Revisa tu conexión e inténtalo de nuevo.
update-failed-data = La información de la actualización no era correcta, así que no se descargó nada.
update-failed-checksum = La descarga no coincidía con su suma de verificación, así que se descartó.
update-failed-disk = No se pudo guardar la descarga: { $detail }
update-failed-install = No se pudo instalar la actualización: { $detail }
update-try-again = Reintentar
update-close = Cerrar


# Power bar switching to tiles once the cards no longer fit on one row
powerbar-tiles-title = La barra de poderes ahora es compacta
powerbar-tiles-text = Tus poderes ya no caben como tarjetas, así que ahora cada uno es una casilla. Deja el cursor sobre una o mantenla pulsada para ver su nombre, su coste y su tecla.

# Estadísticas e historia del mundo
stats-open = Estadísticas e historia
stats-title = Historia del mundo
stats-years = años registrados
stats-living = especies vivas ahora
stats-ever = especies asentadas alguna vez
stats-peak = máximo de especies a la vez
stats-earned = Gloria ganada
stats-population = Población
stats-glory = Gloria
stats-empty = Juega una o dos estaciones y las gráficas se llenarán.
stats-all-tiers = Todos los niveles
stats-by-tier-note = Biomasa total de cada nivel, una vez por estación. La escala es logarítmica: cada línea de la cuadrícula vale diez veces la de abajo.
stats-species-note = Biomasa de las especies de este nivel, una vez por estación (escala logarítmica). Cada línea empieza cuando llega su especie y se corta donde desapareció.
stats-species-note-count = Cuántos individuos tiene cada especie de este nivel, una vez por estación (escala logarítmica). Cada línea empieza cuando llega su especie y se corta donde desapareció.
stats-glory-held = Gloria disponible
stats-glory-rate = Gloria ganada por estación
stats-other = Otras ({ $count })
stats-year = Año { $year }
stats-year-long = Año { $year }
stats-nothing-yet = Aún no vive nada aquí
stats-timeline = Cronología
stats-began = Nació el mundo: { $start }
stats-records-begin = Empiezan los registros (este mundo es más antiguo que su historia)
stats-returned = { $species } regresaron
stats-challenge = Desafío cumplido
stats-endgame = El Olimpo se rinde

# Credits and about
credits-open = Créditos e información · v{ $version }
credits-title = Créditos e información
credits-version = Versión { $version }
credits-created-by = Creado por
credits-license = Sea Keeper es software libre y de código abierto bajo la licencia MIT. Puedes usarlo, copiarlo, modificarlo y compartirlo.
credits-made-with = Hecho con Rust y el motor de juegos Bevy.
credits-sounds = Sonidos
credits-sounds-body = Los cantos de ballena, los coros de peces, los camarones pistola y los ladridos de focas son grabaciones reales de los hidrófonos SanctSound de la NOAA en los Santuarios Marinos Nacionales de EE. UU., de dominio público. Todos los demás sonidos se sintetizan a partir de modelos de instrumentos de la antigua Grecia.
credits-fonts = Tipografías
credits-fonts-body = El texto usa las fuentes Noto de Google, bajo la SIL Open Font License.
credits-science = Ciencia
credits-science-body = El sonido de las burbujas sigue un modelo físico de cómo vibran al formarse.
credits-thanks = Gracias
credits-thanks-body = A quienes graban, estudian y protegen el océano real, y a ti por cuidar este.
credits-software = Software de código abierto
credits-software-body = { $count ->
    [one] Sea Keeper se construye sobre 1 crate de Rust de código abierto. Gracias a quienes lo crearon.
   *[other] Sea Keeper se construye sobre { $count } crates de Rust de código abierto. Gracias a quienes los crearon.
}
credits-licenses-file = El texto completo de cada licencia está en { $file }, junto al juego.

## Daily and shared seas (challenge worlds): the daily sea and sea codes.
menu-challenges = Mar del día y mares compartidos
menu-challenges-sub = El mar de hoy, o el código de mar de un amigo
challenge-intro = Cada mar tiene un código. Juega el mar de hoy, igual para todos, o escribe un código que te envió un amigo. Estos mares empiezan sin laureles, y tu puntuación es la Gloria que ganas en los primeros { $years } años.
challenge-daily-title = El mar de hoy · { $date }
challenge-sea-line = Mapa { $size } · código { $code }
challenge-daily-rules = Todos los que juegan hoy empiezan aquí. Cada día a medianoche UTC surge un mar nuevo. Compara tu Gloria tras { $years } años con la de tus amigos.
challenge-daily-mods = Tus mods cambian el mar de hoy, así que no coincidirá con el de quienes juegan sin ellos.
challenge-best-today = Tu mejor resultado de hoy: { $glory } de Gloria
challenge-play-daily = Jugar el mar de hoy
challenge-continue-daily = Continuar
challenge-code-title = Jugar un código de mar
challenge-code-text = ¿Un amigo te pasó un código? Escríbelo o pégalo para empezar exactamente el mismo mar.
challenge-play-code = Jugar este mar
challenge-share-hint = Para compartir un mar, copia su código en Mundos y partidas guardadas, o en el menú del juego (Esc).
challenge-played = Tus mares del día y compartidos
code-paste = Pegar
code-placeholder = XXXX-XXXX-XXXX
code-empty = Escribe o pega un código de 12 letras y dígitos (16 si el mar se hizo con mods).
code-ok = { $start } · mapa { $size }
code-error-length = Un código de mar tiene 12 letras y dígitos, o 16 si el mar se hizo con mods.
code-error-character = Un código de mar solo usa letras y dígitos.
code-error-typo = Este código tiene una errata. Compáralo con el de tu amigo.
code-error-newer = Este código viene de una versión más nueva de Sea Keeper. Actualiza para jugarlo.
code-error-invalid = Esto no es un código de mar.
code-mods-code-has-none = Este mar se hizo sin mods. Tus mods cambian el juego, así que tu mar será distinto. Desactívalos en Ajustes, Mods para que coincida.
code-mods-none-loaded = Este mar se hizo con mods que no tienes activados, así que tu mar será distinto. Pregunta a tu amigo qué mods usa.
code-mods-different = Este mar se hizo con otros mods (u otras versiones), así que tu mar será distinto. Pregunta a tu amigo qué mods usa.
sea-code = Código de mar
code-copy = Copiar
code-copied = Copiado
challenge-score = Puntuación: { $glory } de Gloria en { $years } años
challenge-year-progress = Año { $year } de { $years } · { $glory } de Gloria hasta ahora
challenge-unscored = Aún sin puntuar ({ $years } años)
challenge-daily-chip = Mar del día { $date }
challenge-code-chip = Código de mar
challenge-daily-name = Mar del día { $date }
challenge-code-name = Mar { $code }
challenge-done-title = Mar puntuado
challenge-done = { $glory } de Gloria en { $years } años. Comparte el código { $code } y mira quién lo hace mejor.
log-challenge-daily = El mar de hoy: igual para todos y sin laureles. Tu puntuación es la Gloria ganada en { $years } años. Código: { $code }
log-challenge-code = Un mar compartido, sin laureles. Tu puntuación es la Gloria ganada en { $years } años. Código: { $code }

## Mods page (settings)
mods-intro = Los mods añaden especies, desafíos y traducciones, o cambian los sonidos y los números del juego. Pon cada mod en su propia carpeta dentro de la carpeta de mods. Los mods se cargan de arriba abajo, así que el de más abajo gana cuando dos cambian lo mismo.
mods-none = Todavía no hay mods. Pon la carpeta de un mod en la carpeta de mods y reinicia el juego.
mods-loaded = Cargado
mods-off = Apagado
mods-failed = No se cargó
mods-on-next = Activo al reiniciar
mods-off-next = Apagado al reiniciar
mods-restart = Los cambios en los mods se aplican la próxima vez que inicies Sea Keeper.
mods-open-folder = Abrir carpeta de mods
mods-where = Carpeta de mods:
mods-list-none = ningún mod

## La lección de Tritón: el mar de práctica guiado
menu-tutorial = Aprende con Tritón
menu-tutorial-sub = Un breve mar de práctica guiado para tu primera vez
lesson-opening = Aquí Tritón, Poseidón. Este es un mar de práctica en mar abierto. Aquí no se guarda nada, así que puedes desordenarlo todo lo que quieras.
lesson-step = Lección de Tritón, { $n } de { $total }
lesson-waiting = Tritón espera a que lo pruebes.
lesson-skip-step = Saltar este paso
lesson-leave = Dejar la lección
lesson-new-sea = Empezar mi propio mar
lesson-stay = Quedarme un rato
lesson-welcome-title = Un mar de práctica
lesson-welcome = En este trozo de mar abierto solo viven diatomeas y otras algas a la deriva, que fabrican alimento con la luz del sol. Tu tarea es levantar una cadena trófica sobre ellas, desde diminutos herbívoros hasta ballenas. No puedes colocar ni un solo animal: tú das forma al agua y la vida decide si viene.
lesson-look-title = Mira a tu alrededor
lesson-look = Mantén pulsado el botón derecho del ratón y arrastra para girar la vista, y usa la rueda para acercar. { $pan } mueven la vista y { $turn } la giran. Pruébalo ahora.
lesson-look-pad = Mueve el stick derecho para desplazar la vista y aprieta los gatillos para acercar. El stick izquierdo mueve el cursor. Pruébalo ahora.
lesson-chain-title = La cadena trófica
lesson-chain = Abre el Códice arriba en la pantalla (brilla). Muestra cada especie por nivel: algas abajo, luego los herbívoros que se las comen, peces pequeños, cazadores y, arriba del todo, las grandes ballenas. Cada nivel vive del de abajo.
lesson-species-title = Quién come qué
lesson-species = Elige cualquier especie en el Códice. El verde marca lo que come y el rojo lo que se la come, y el panel lateral dice cuánta comida encuentra y cuánto le falta para venir. Herbívoros como los copépodos necesitan un excedente de algas. Cierra el Códice cuando termines.
lesson-seed-title = Alimenta a las algas
lesson-seed = Aquí a las algas les falta hierro. Elige Sembrar las aguas en la barra de poderes (brilla) y haz clic en el mar cerca de las algas. Suelta polvo rico en hierro, como hacen de verdad las tormentas del desierto. Cada poder cuesta Gloria, que ves arriba.
lesson-seed-pad = Aquí a las algas les falta hierro. Pulsa { $prev } o { $next } para elegir Sembrar las aguas (brilla), apunta al mar cerca de las algas y pulsa A. Suelta polvo rico en hierro, como hacen de verdad las tormentas del desierto. Cada poder cuesta Gloria, que ves arriba.
lesson-speed-title = Deja correr el tiempo
lesson-speed = Hasta ahora el tiempo ha estado detenido. La vida avanza por estaciones. Acelera el tiempo a 3x o más con los botones de arriba a la derecha (brillan). Puedes pausar cuando quieras.
lesson-newcomers-title = Espera a los recién llegados
lesson-newcomers = Cuando las algas tienen comida de sobra, los herbívoros lo notan y envían fundadores, pero solo a las aguas que has trabajado hace poco. La zona que sembraste brilla en dorado durante un año. Deja correr el tiempo y mira el registro de Tritón a la izquierda. En un mar real esto tarda unas estaciones; aquí lo he acelerado.
lesson-settle-title = Ayúdalos a asentarse
lesson-settle = Los fundadores aún no se han asentado. Deben mantener su número por encima de un mínimo durante unas estaciones. Sigue alimentando las algas bajo ellos: Agitar corrientes (brilla) sube agua rica desde el fondo. Si desaparecen, otros volverán a intentarlo más tarde.
lesson-glory-title = Gloria y desafíos
lesson-glory = Cada especie asentada te da Gloria cada estación, y una próspera da más. Gástala en poderes. Los desafíos del Olimpo, arriba a la izquierda, dan recompensas, y se desbloquean poderes nuevos a medida que crece tu cadena trófica.
lesson-done-title = Fin de la lección
lesson-done = Ya sabes lo básico: da forma al agua, deja correr el tiempo y ayuda a los recién llegados a asentarse. Empieza tu propio mar cuando quieras, o quédate a jugar aquí. Este mar de práctica no se guarda.
## Polar seas and the deep water column

start-polar = Mares polares
tab-polar = Polar
branch-polar = mares polares
branch-blurb-polar = El lejano norte helado. Las algas crecen bajo el hielo marino, y todo espera a la primavera.
branch-energy-polar = luz del sol a través del hielo
opening-polar = Tritón: Señor, el mar está vacío y el Olimpo se ríe. Allá en el norte el agua está helada y el sol de invierno apenas sale, pero ya crecen algas bajo el hielo. Abrígate.
guide-welcome-polar = Tu mar empieza en el lejano norte, donde las algas crecen bajo el hielo marino. Todo lo demás hay que atraerlo, y no puedes darle órdenes ni a un solo pez. Tú das forma al agua; la vida decide.
species-ice_algae = Algas del hielo
species-ice_algae-fact = La diatomea Melosira arctica cuelga en hebras bajo el hielo marino, algunas de varios metros. Cuando el hielo se derrite, sus grumos se hunden rápido y alimentan el fondo, miles de metros más abajo.
species-phaeocystis = Phaeocystis
species-phaeocystis-fact = Las células de Phaeocystis pueden vivir solas o juntarse por miles en bolas de gelatina lo bastante grandes para verse. Sus floraciones ayudan a darle al mar su olor, y las aves marinas lo siguen para encontrar comida.
species-arctic_copepod = Copépodo ártico
species-arctic_copepod-fact = Los copépodos Calanus del Ártico se atiborran en la floración de primavera y la guardan como aceite, que puede ser más de la mitad de su peso seco. Luego se hunden cientos de metros, a veces más de un kilómetro, y duermen todo el invierno.
species-ice_amphipod = Anfípodo del hielo
species-ice_amphipod-fact = Gammarus wilkitzkii pasa toda su vida agarrado a la cara inferior del hielo marino, comiendo las algas de allí. No vive en ningún otro sitio de la Tierra, así que viaja adonde vaya el hielo.
species-arctic_clam = Almeja truncada
species-arctic_clam-fact = Mya truncata vive enterrada en el fango ártico y sorbe comida del agua con un sifón que se estira hasta cuatro veces el largo de su concha. Las almejas como ella son la comida favorita de la morsa.
species-arctic_cod = Bacalao ártico
species-arctic_cod-fact = El bacalao ártico vive más al norte que ningún otro pez, pasados los 84° N. Unas proteínas anticongelantes en su sangre impiden que crezcan cristales de hielo, y los jóvenes se esconden en grietas del hielo. Focas, belugas, narvales y aves marinas dependen de él.
species-ringed_seal = Foca anillada
species-ringed_seal-fact = Las focas anilladas mantienen abiertos sus agujeros para respirar todo el invierno rascando el hielo con sus fuertes garras. Las madres cavan cuevas en la nieve sobre el hielo, encima de un agujero, y las crías nacen dentro.
species-beluga = Beluga
species-beluga-fact = A las belugas las llaman canarios del mar por sus silbidos, chillidos, gorjeos y chasquidos. A diferencia de la mayoría de las ballenas, sus vértebras del cuello no están soldadas, así que pueden asentir y girar la cabeza.
species-narwhal = Narval
species-narwhal-fact = El colmillo del narval es un diente: casi siempre el izquierdo, que en los machos sale en espiral atravesando el labio superior y llega a medir unos 3 metros. Los narvales bajan a unos 1.200 metros para cazar bacalaos y fletanes.
species-walrus = Morsa
species-walrus-fact = Las morsas encuentran las almejas en el fango con sus sensibles bigotes y luego sorben la parte blanda de la concha sin masticar. Un adulto puede comer de 3.000 a 6.000 almejas en una sola comida.
species-bowhead_whale = Ballena de Groenlandia
species-bowhead_whale-fact = La ballena de Groenlandia puede vivir más de 200 años. Cazadores de Alaska han encontrado puntas de arpón de piedra y de hierro del siglo XIX dentro de ballenas vivas, y estas ballenas abren agujeros en el hielo con su pesado cráneo.
species-polar_bear = Oso polar
species-polar_bear-fact = Oficialmente, el oso polar es un mamífero marino: pasa casi toda su vida sobre el hielo marino y caza sobre todo focas anilladas. En el Alto Ártico canadiense, un oso mata unas 43 focas anilladas al año, muchas de ellas crías.
species-greenland_shark = Tiburón de Groenlandia
species-greenland_shark-fact = El radiocarbono de sus cristalinos indica que el tiburón de Groenlandia vive al menos 272 años y quizá más de 500, más que cualquier otro vertebrado. Crece alrededor de un centímetro al año y solo madura hacia los 150.
species-bristlemouth = Pez boca de cerdas
species-bristlemouth-fact = Los peces boca de cerdas, del tamaño de un dedo y con dientes como agujas, quizá sean los vertebrados más numerosos de la Tierra, más que todas las aves y mamíferos juntos. Casi nadie ha oído hablar de ellos.
species-vampire_squid = Calamar vampiro
species-vampire_squid-fact = Pese a su nombre, el calamar vampiro come nieve marina: plancton muerto, excrementos y otras migajas que caen desde arriba. Pesca con un filamento pegajoso de hasta ocho veces su longitud, envuelve lo atrapado en moco y se come la bola.
species-anglerfish = Rape abisal
species-anglerfish-fact = Las hembras de rape abisal agitan un señuelo luminoso encendido por bacterias. En algunas especies, los diminutos machos muerden a una hembra y se fusionan con ella de por vida, compartiendo su sangre, y lo consiguen porque esas especies han perdido parte de su sistema inmunitario.
species-stoplight_loosejaw = Pez dragón de luz roja
species-stoplight_loosejaw-fact = Este pez dragón enciende un foco rojo que casi nada en las profundidades puede ver, y él sí ve el rojo gracias a un pigmento que obtiene, curiosamente, de la clorofila de los copépodos que come. Su mandíbula no tiene suelo, así que se cierra muy rápido.
goal-ice_amphipods-title = Pastadores bocabajo
goal-ice_amphipods-text = Asienta anfípodos del hielo.
goal-ice_amphipods-done = Los anfípodos del hielo pasan toda su vida agarrados a la cara inferior del hielo marino y no viven en ningún otro sitio. Su mundo está bocabajo, y parece que les da igual.
goal-polar_four-title = Jardín bajo el hielo
goal-polar_four-text = Ten cuatro especies de los mares polares asentadas.
goal-polar_four-done = Cuatro especies bajo el hielo. En el Alto Ártico, las algas que crecen bajo el hielo marino pueden ser la mayor parte de la comida, y empiezan a crecer cuando el sol apenas ha vuelto.
goal-arctic_cod-title = Anticongelante
goal-arctic_cod-text = Asienta bacalaos árticos.
goal-arctic_cod-done = ¡Bacalao ártico! Su sangre lleva proteínas anticongelantes, y casi todas las focas, ballenas y aves marinas de aquí dependen de él. Hades pregunta si funciona en el Estigia.
endgame-ice_crown-title = Corona de hielo
endgame-ice_crown-text = Asienta ballenas de Groenlandia y osos polares, y narvales o belugas, en los mares polares.
endgame-ice_crown-done = El Olimpo te cede el hielo. Las ballenas de Groenlandia pueden vivir más de 200 años, y se han sacado puntas de arpón del siglo XIX de ballenas vivas. A Zeus de pronto le interesa mucho su dieta. (Copépodos.)
ach-polar_tier_3-title = Hielo fino
ach-polar_tier_3-text = Llega al nivel 3 en una partida empezada en los mares polares.
ach-endgame_ice_crown-title = Señor del hielo
ach-endgame_ice_crown-text = Gana el final Corona de hielo.
ach-narwhal-title = Unicornio del mar
ach-narwhal-text = Asienta narvales.

# The Olympus Gazette: Olympus's yearly newspaper about your sea
gz-open = Gaceta del Olimpo
settings-gazette = Ofrecer la Gaceta del Olimpo cada año nuevo
stats-prank = { $species } le gastó una broma a { $god }
stats-offering = Ofrenda a { $god }
gz-masthead = La Gaceta del Olimpo
gz-motto = Todas las noticias que caen del cielo. Fundada antes del tiempo.
gz-edition = Edición del año { $year }
gz-price = Un óbolo
gz-extra = ¡Extra! ¡Extra!
gz-notice = Ya salió la Gaceta del Olimpo del año { $year }. El Olimpo tiene opiniones sobre tu mar.
gz-read = Leerla
gz-later = Luego
gz-older = Anterior
gz-newer = Siguiente
gz-empty = Aún no hay números. La primera Gaceta sale cuando termine el año 1.
gz-byline-1 = Por Hermes, nuestro reportero más rápido
gz-byline-2 = Por Atenea, que ya lo veía venir
gz-byline-3 = Por Apolo, que además le compuso una canción
gz-grudges = Parte de rencores
gz-grudges-none = Este año nadie le gastó una broma a ningún dios. Al Olimpo le parece sospechoso.
gz-grudge-pranked = { $count ->
        [one] una broma
       *[other] { $count } bromas
    }
gz-grudge-meddled = { $count ->
        [one] se vengó una vez
       *[other] se vengó { $count } veces
    }
gz-grudge-paid = { $count ->
        [one] calmado con una ofrenda
       *[other] calmado con { $count } ofrendas
    }
gz-quote = La frase del año
gz-quote-line = «{ $line }»
gz-quote-by = { $species }, a { $god }
gz-census = Llegadas y despedidas
gz-census-none = Nadie llegó. Nadie se fue. El Olimpo se aburre.
gz-moved-in = Se instalaron: { $list }
gz-died-out = Desaparecieron: { $list }
gz-weather = El tiempo
gz-weather-mild = Templado todo el año. Zeus dice que estaba ocupado.
gz-weather-heat = { $count ->
        [one] Una ola de calor. Helios dice que no estuvo ni cerca.
       *[other] { $count } olas de calor. Helios dice que no estuvo cerca de ninguna.
    }
gz-markets = Mercados
gz-markets-line = La Gloria sube { $glory } en el año. La ambrosía, estable. El néctar, algo pegajoso.
gz-classifieds = Anuncios
gz-ad-1 = PERDIDO: un rayo. Visto por última vez bajo una nutria marina. Se gratificará. Preguntar por Z.
gz-ad-2 = SE VENDE: carro del sol, un solo dueño, algunas quemaduras. Contactar con H., en el cielo.
gz-ad-3 = SE BUSCAN vecinos tranquilos. Ni ballenas, ni gambas, ni pepinos de mar. Razón: monte Olimpo.
gz-ad-4 = SE REGALA: odre de vientos, casi vacío. No abrir. NO abrir. Eolo.
gz-ad-5 = CLASES DE LIRA con el mismísimo dios de la música. Abstenerse criaturas marinas. Apolo.
gz-ad-6 = SE NECESITA mensajero. Debe ser más rápido que un atún. Sandalias incluidas. Preguntar por H.
gz-ad-7 = DESAPARECIDAS: varias focas. Responden a «Proteo, deja de contar».
gz-ad-8 = SE BUSCA cuidador de lechuza para el fin de semana. La lechuza es más sabia que tú. Se paga en aceitunas. Preguntar por A.
gz-ad-9 = AVISO de Hades: el inframundo no es una oficina de objetos perdidos. Dejad de mandar ballenas.
gz-endgame-1-head = El Olimpo se rinde
gz-endgame-1-body = Tras una reunión de once minutos, los dioses admitieron que el mar de Poseidón lo ha logrado: { $title }. Zeus lo llamó «pura suerte» y se fue temprano.
gz-tier-1-head = Al mar le salen dientes
gz-tier-1-body = Los primeros animales del nivel { $tier } se han instalado en el mar de Poseidón. El Olimpo dijo que esto nunca pasaría, y lo mantiene.
gz-tier-2-head = La cadena alimentaria vuelve a crecer
gz-tier-2-body = Ha llegado el nivel { $tier }. Deméter quiere saber quién alimenta tantas bocas. Poseidón dice: «se alimentan entre ellos».
gz-began-1-head = Abre un mar nuevo
gz-began-1-body = Poseidón ha empezado un mar nuevo: { $start }. El Olimpo le da un año. Nuestro crítico, seis meses.
gz-settled-1-head = Llega { $species } y no piensa irse
gz-settled-1-body = El recién llegado se ha instalado para siempre. El Olimpo ya ha presentado una queja por ruido, por si acaso.
gz-settled-2-head = Nuevo en el barrio: { $species }
gz-settled-2-body = Poseidón lo llama «un triunfo». Zeus lo llama «un pez». Ninguno quiso responder preguntas.
gz-settled-3-head = El mar se anima
gz-settled-3-body = { $species } se ha instalado en el mar de Poseidón. Nuestro reportero le pidió declaraciones. No hizo ninguna.
gz-died-1-head = Necrológica: { $species }
gz-died-1-body = Ya no está en el mar de Poseidón. Le sobreviven sus depredadores, que ahora pasan hambre. El Olimpo envió flores. Se hundieron.
gz-died-2-head = Adiós, { $species }
gz-died-2-body = Se ha ido el último. Hades informa de una nueva llegada allá abajo y dice que el papeleo es una pesadilla.
gz-collapsed-1-head = Se desploma { $species }
gz-collapsed-1-body = Los analistas del Olimpo culpan a Poseidón. Poseidón culpa a los analistas.
gz-collapsed-2-head = Malos tiempos: { $species }
gz-collapsed-2-body = Quedan demasiado pocos para seguir adelante. El Olimpo envía sus mejores deseos, y nada más.
gz-returned-1-head = Ha vuelto: { $species }
gz-returned-1-body = Se fue dando un portazo. Ahora vuelve como si nada. Un clásico.
gz-whalefall-1-head = Cae una ballena; Hades, encantado
gz-whalefall-1-body = Una ballena se ha hundido hasta el fondo y todo un pueblo de gusanos, cangrejos y mixinos se ha mudado para comérsela. Hades lo llama «una sorpresa preciosa».
gz-pranked-1-head = A { $god } «no le molestan» las bromas del mar
gz-pranked-1-body = { $count ->
        [one] Tras una broma este año, { $god } declaró que fue «muy gracioso» y que «se está ocupando del asunto».
       *[other] Tras { $count } bromas este año, { $god } declaró que fue «muy gracioso» y que «se está ocupando del asunto».
    }
gz-pranked-2-head = Otra broma a { $god }
gz-pranked-2-body = { $count ->
        [one] Una broma este año, y subiendo.
       *[other] { $count } bromas este año, y subiendo.
    } El Olimpo ha pedido a Poseidón que ate corto a sus criaturas. Poseidón preguntó qué es una correa.
gz-pranked-3-head = El Olimpo exige respuestas
gz-pranked-3-body = { $count ->
        [one] ¿Quién le gastó una broma a { $god }? Las criaturas del mar lo niegan todo, entre risitas.
       *[other] ¿Quién no para de gastarle bromas a { $god }? ¡{ $count } veces este año! Las criaturas del mar lo niegan todo, entre risitas.
    }
gz-meddled-1-head = { $god } contraataca
gz-meddled-1-body = Hubo venganza. Nuestra sección de ciencia señala que el mar quizá salió ganando. { $god } lo niega.
gz-meddled-2-head = { $god } se desquita, más o menos
gz-meddled-2-body = { $count ->
        [one] Una venganza divina este año.
       *[other] { $count } venganzas divinas este año.
    } Por algún motivo, el plancton está mejor que nunca.
gz-offerings-1-head = Poseidón pide perdón
gz-offerings-1-body = Poseidón pagó { $glory } de Gloria en ofrendas este año. Fuentes cercanas al mar dicen que no lo sentía en absoluto.
gz-snubbed-1-head = Los dioses disfrutan de visitas tranquilas
gz-snubbed-1-body = { $count } visitas este año terminaron sin ninguna broma. El Olimpo está preocupado. ¿Qué estarán tramando?
gz-challenge-1-head = Poseidón aprueba el examen del Olimpo
gz-challenge-1-body = Desafío superado: { $title }. Los examinadores exigen un recuento.
gz-power-1-head = Nuevo poder para Poseidón
gz-power-1-body = Poseidón ya puede usar { $power }. En el Olimpo han empezado a cerrar las puertas con llave por la noche.
gz-heat-1-head = El mar, a fuego lento
gz-heat-1-body = { $count ->
        [one] Una ola de calor coció las aguas someras este año.
       *[other] { $count } olas de calor cocieron las aguas someras este año.
    } Helios ha emitido un comunicado: «Yo no fui».
gz-vents-1-head = Se enfría una fumarola
gz-vents-1-body = { $count ->
        [one] Una fumarola hidrotermal se apagó este año.
       *[other] { $count } fumarolas hidrotermales se apagaron este año.
    } Hefesto niega haberse dejado la fragua apagada.
gz-boom-1-head = Auge: { $species }
gz-boom-1-body = Un { $pct } % más que el año pasado. Nadie en el Olimpo sabe explicarlo, así que han dejado de intentarlo.
gz-boom-2-head = Mires donde mires: { $species }
gz-boom-2-body = Su número sube un { $pct } % este año. Deméter ha pedido la receta.
gz-quiet-1-head = No pasa nada en el mar
gz-quiet-1-body = Nuestros reporteros esperaron noticias todo el año. El mar no colaboró. Zeus lo llamó «el mejor año en mucho tiempo».
gz-quiet-2-head = El mar: sigue ahí
gz-quiet-2-body = Un año tranquilo bajo las olas. El Olimpo sospecha que las criaturas están tramando algo.
# Cómo le va a una especie: la tarjeta del panel, los avisos de Tritón y las causas de un colapso.
doing-title = Cómo le va
doing-growing = Creciendo, { $percent }% por estación
doing-steady = Se mantiene estable
doing-shrinking = Menguando, { $percent }% por estación
doing-crash-in =
    { $seasons ->
        [one] Colapsa la próxima estación a este ritmo
       *[other] Colapsa en unas { $seasons } estaciones a este ritmo
    }
doing-new = Demasiado nueva para saber hacia dónde va
doing-last-season = Última estación
doing-so-far = Esta estación hasta ahora
doing-gained = Ganado
doing-lost = Perdido
doing-needs = Lo que necesita
doing-tip = Tritón: { $text }
loss-age = Vejez
loss-crowding = Hacinamiento
loss-cold = Demasiado frío
loss-heat = Demasiado calor
loss-habitat = Fuera de su rango
loss-eaten = Comido por: { $species }
need-light = Luz solar
need-sulfide = Química de las fumarolas
need-methane = Metano de las filtraciones
need-nitrate = Nitrato
need-iron = Hierro
need-silica = Sílice
need-food = Comida
need-warmth = Temperatura
need-room = Espacio
need-safety = A salvo de depredadores
need-breeding = Cría
need-word-plenty = De sobra
need-word-enough = Suficiente
need-word-low = Poco
need-word-scarce = Escaso
need-word-limit = { $text } · lo frena
need-warmth-value = { $temp } °C, le gusta de { $low } a { $high }
need-breeding-on = En temporada
need-breeding-off = Fuera de temporada
need-room-tight = Muy apretado
need-safety-low = Muy cazado
cause-eaten = Se lo comen más rápido de lo que crece, sobre todo { $species }.
cause-hunger = No encuentra suficiente comida.
cause-nutrient = Le falta { $text }.
cause-light = Le llega muy poca luz solar.
cause-sulfide = Le llega muy poca química de las fumarolas.
cause-methane = Le llega muy poco metano de las filtraciones.
cause-cold = El agua está demasiado fría para él.
cause-heat = El agua está demasiado caliente para él.
cause-habitat = Gran parte ha ido a parar donde no puede sobrevivir.
cause-crowding = Está demasiado apretado, así que se va reduciendo.
cause-off-season = Está fuera de su temporada de cría, así que crece despacio.
cause-none = Nada lo frena.
hint-power = { $power } ayudaría, Señor.
hint-hunters = Los cazadores de { $species } ayudarían, Señor: { $list }.
hint-no-hunters = Nada en este mar caza a { $species } todavía.
hint-food = Ayuda a crecer a su comida: { $list }.
hint-temp = Le va mejor entre { $low } y { $high } °C. La capa Buen hogar muestra dónde.
log-shrinking = { $species }: cae rápido
feed-shrinking = { $text } Unas { $seasons } estaciones antes de colapsar, Señor.
feed-shrinking-one = { $text } Colapsa la próxima estación si nada cambia, Señor.
feed-why = Por qué: { $text }
layer-fit = Buen hogar para la especie elegida
legend-fit-low = no puede vivir aquí
legend-fit-high = prospera
legend-fit-note = Luz solar, nutrientes, temperatura y comida, ahora mismo. Sin contar depredadores.
zone-trend-up = Creciendo
zone-trend-down = Menguando
legend-fit = Buen hogar para { $species }
sp-show-fit = Mostrar dónde le iría bien

# Label over a working power: what has changed in the life there since it was used.
cast-plankton = Plancton
cast-grazers = Herbívoros
cast-change = { $who } { $pct }

# Zone panel: newcomers only settle where Poseidon has used a power lately.
zone-chip-tended = Atendida
zone-tended = Aquí pueden asentarse recién llegados durante { $seasons } { $seasons ->
        [one] estación más
       *[other] estaciones más
    }.
zone-untended = Sin atender: aquí no se asienta nadie nuevo. Usa un poder cerca para llamarlos.

# Trouble Triton warns of a season ahead, and the power that answers it.
log-heatwave-coming = Se acerca una ola de calor
feed-heatwave-coming = Señor, Helios prepara una ola de calor para el próximo verano. Los corales y el kelp se cuecen con ella. Agita las corrientes sobre ellos cuando llegue: el agua fría de abajo la suaviza.
log-dead-zone-coming = Se acerca una zona muerta
feed-dead-zone-coming = Una gran floración se está muriendo y hundiendo aquí. La próxima estación, la descomposición agotará el oxígeno de abajo y asfixiará todo lo que viva allí. Agita las corrientes encima antes y el agua seguirá fresca.
log-dead-zone = Zona muerta
feed-dead-zone = El agua bajo esta floración se ha quedado sin oxígeno, como el golfo de México casi todos los veranos. Agita las corrientes encima para llevar oxígeno abajo antes de que los animales se asfixien.

# Added to every opening line: new species only settle where the player uses powers.
opening-tend = Pero nada nuevo vendrá por sí solo. La vida sigue a tu mano: usa un poder cerca de casa y los recién llegados se asentarán donde hayas trabajado.

# Combos: a power used at the right moment does more.
log-combo-tidal = ¡Remolino de marea!
feed-combo-tidal = Agitaste en marea viva: la luna tira contigo y el agua se revuelve el doble.
log-combo-storm = ¡Floración de tormenta!
feed-combo-storm = Sembraste en una tormenta: el hierro cayó sobre todo el nitrato que subió la tormenta. Viene una floración.
log-combo-song = ¡Canto viajero!
feed-combo-song = Agitaste donde canta la caracola: la corriente lleva el canto y suena una estación más.

# Deaths in a dead zone, in the species drawer.
loss-suffocated = Asfixiado en una zona muerta
cause-suffocated = Una zona muerta: la floración podrida agotó el oxígeno de abajo.

## Needs bubbles over the sea
scout-untended = Espera agua atendida
scout-hungry = Comida aquí: { $percent } % de lo que necesita
scout-coming = En camino: { $percent } %
scout-and-more = { $species } y { $count } más
scout-use = Usar { $power }

# Flow layers: currents, rising and sinking water, and both in 3D.
layer-currents = Corrientes
layer-updown = Agua que sube y baja
layer-flow3d = Corrientes en 3D
legend-colder = más fría de lo normal
legend-warmer = más cálida de lo normal
legend-currents-note = Las flechas van con la corriente, aceleradas para que se vean. Las corrientes llevan consigo agua cálida y fría.
legend-currents-deep = A esta profundidad no hay corrientes. Solo se desplazan las capas iluminada y de penumbra.
legend-rising = sube
legend-sinking = baja
legend-updown-note = El agua que sube trae agua fría y rica en nutrientes desde abajo. Las tormentas, el viento, las mareas y Agitar corrientes la aumentan.
legend-flow3d-note = Las flechas muestran adónde va el agua, coloreadas según su temperatura y aceleradas para que se vean.

# Animals on the move between patches
log-wander = { $species } en marcha
feed-wander-hunger = Muy poca comida para tantos. Un grupo de { $species } partió en busca de mejores aguas.
feed-wander-crowding = Demasiado apretados, un grupo de { $species } partió hacia aguas más amplias.
feed-wander-hunted = { $eaters } no dejaban de cazarlos, así que un grupo de { $species } partió hacia aguas más seguras.
log-wander-arrived = { $species } llegaron a nuevas aguas
feed-wander-arrived = El grupo viajero de { $species } llegó a nuevas aguas con el { $percent } % de sus miembros.
log-wander-lost = { $species } murieron de hambre en el camino
feed-wander-lost = El grupo viajero de { $species } no encontró nada que comer en el camino. Las buenas aguas entre dos lugares permiten cruzar a los grupos.
