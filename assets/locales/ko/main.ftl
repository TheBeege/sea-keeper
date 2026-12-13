# Sea Keeper: 한국어 (Korean)

language-name = 한국어

## Main menu

menu-title = SEA KEEPER
menu-intro = 바다는 텅 비었고 올림포스는 웃고 있습니다. 물고기 한 마리에게도 명령할 수는 없지만, 해저를 흔들고, 해류를 휘젓고, 바다에 씨를 뿌릴 수는 있습니다. 조건을 만들어 주면 생명은 찾아옵니다.
menu-controls =
    오른쪽 드래그 회전  |  휠 확대/축소  |  { $pan } 이동  |  { $updown } 위/아래  |  { $turn } 방향 전환
    { $powers } 권능  |  Esc 취소  |  { $pause } 일시정지  |  { $speed } 속도  |  { $overlay } 오버레이
    { $slice } 수심 단면  |  { $saveload } 저장/불러오기  |  { $mute } 음소거
menu-continue = 이어서 하기

## Starting branches

start-vents = 열수구
start-seeps = 냉용수
start-open = 대양
start-kelp = 켈프 숲
start-reef = 산호초

## Map size (new-game menu)

map-size = 지도 크기
map-size-classic = 클래식
map-size-medium = 보통
map-size-large = 넓게
map-size-huge = 광활하게
map-specs = 권장 사양: { $cores }코어 프로세서, 메모리 { $ram }GB, { $gpu }.
map-gpu-integrated = 내장 그래픽
map-gpu-dedicated = GTX 1060, RX 580 또는 Apple M1급 그래픽
map-specs-note = 추정치입니다. 지도가 클수록 주로 더 빠른 프로세서가 필요합니다.

## Codex tabs

tab-vents = 열수구
tab-seeps = 냉용수
tab-open = 대양
tab-kelp = 켈프
tab-reef = 산호초

## Branch names inside sentences

branch-vents = 열수구
branch-seeps = 냉용수
branch-open = 대양
branch-kelp = 켈프 숲
branch-reef = 산호초

## HUD

hud-codex = 도감
speed-mult = { $mult }x
## Seasons

season-spring = 봄
season-summer = 여름
season-autumn = 가을
season-winter = 겨울

## Depth bands

band-sunlit = 유광층
band-twilight = 박광층
band-midnight = 무광층
band-abyss = 심해층
band-seafloor = 해저
view-surface = 표층
view-twilight = 박광층
view-midnight = 무광층
view-abyss = 심해층

## Overlays

## Powers

power-earth-shake = 대지 흔들기
power-stir-currents = 해류 휘젓기
power-seed-waters = 바다에 씨 뿌리기
power-raise-seabed = 해저 융기
power-help-earth-shake = 대지 흔들기: 해저를 들어 올려 열수구를 새로 엽니다. 기존 열수구를 겨냥하면 막아 버립니다. 열수구는 수십 년 동안 화학합성 생물을 먹여 살리다가 서서히 식습니다. 실제 열수구는 중앙 해령을 따라 모여 있으니 해령 근처를 노려 보세요. 서쪽 사면의 희끄무레한 둔덕을 흔들면 냉용수가 깨어납니다. 느리지만 마르지 않는 메탄 샘입니다.
power-help-stir-currents = 해류 휘젓기: 5x5 구역의 용승을 두 계절 동안 강화합니다. 차갑고 영양이 풍부한 심층수가 빛이 드는 곳까지 올라오고, 플랑크톤이 뒤따릅니다. 얕은 해안에서는 켈프를 키웁니다.
power-help-seed-waters = 바다에 씨 뿌리기: 화산재나 사막 먼지처럼 철과 규산을 3x3 구역에 뿌립니다. 규조류는 둘 다 필요하며, 실제 바다의 상당 부분에서 부족한 것이 바로 철입니다.
power-help-raise-seabed = 해저 융기: 해저를 지금 수심의 절반까지 들어 올립니다(이웃 구역은 4분의 1). 비싸지만 켈프와 산호, 해달이 들어와 살 수 있는 새 여울을 만듭니다. 얕은 퇴는 지구에서 손꼽히는 풍요로운 어장입니다.

## Why a power failed

err-not-enough-glory = 영광이 부족합니다 ({ $need } 중 { $have })
err-cooldown = 아직 충전 중입니다 ({ $ticks }주 남음)
err-out-of-bounds = 그 구역은 지도 밖입니다
err-no-sunlit-water = 씨 뿌리기는 햇빛이 드는 물에서만 됩니다
err-already-shallow = 이곳 해저는 포세이돈이 올릴 수 있는 만큼 이미 올라와 있습니다

## Olympus's challenges

goals-all-done = 모든 도전 과제를 마쳤습니다. 올림포스는 더 낼 문제가 없고, 솔직히 좀 샘이 났습니다.
goal-line = * { $title } (+{ $reward }): { $text }

## Codex and species page

state-locked = 잠김
state-eligible = 올 수 있음
state-establishing = 정착 중
state-established = 정착함
state-cooldown = 떠남, 돌아올 수도 있음
info-nobody-yet = 아직 없음
info-lives-in = 서식: { $bands }, { $low }~{ $high } °C
info-on-vent = , 열수구 위
info-near-vent = , 열수구에서 { $zones }구역 이내
list-sep = ,{" "}
food-symbiont = 몸속에 사는 세균을 통해 얻는 황화물
energy-light = 빛
energy-sulfide = 황화물
energy-methane = 메탄

## Zone inspector

zone-empty = 비어 있음
## Saves

save-done = 저장했습니다. 신도 체크포인트는 좋아합니다.
save-failed = 저장하지 못했습니다: { $error }
load-done = 불러왔습니다. 바다는 기억합니다.
load-failed = 불러오지 못했습니다: { $error }
load-none = 아직 빠른 저장이 없습니다. { $key }를 눌러 저장하세요.
welcome-back = 돌아오셨군요, 주군. 바다는 주군 없이도 그럭저럭 흘러갔습니다.

## Triton's feed

opening-vents = 트리톤: 주군, 바다는 텅 비었고 올림포스는 웃고 있습니다. 그래도 해령의 열수구는 따뜻하고, 세균이 자리를 잡았습니다.
opening-seeps = 트리톤: 주군, 바다는 텅 비었고 올림포스는 웃고 있습니다. 저 아래 사면에서는 진흙 사이로 천연가스가 새어 나오고, 미생물이 그걸 먹고 있습니다. 느리고 꾸준하고, 썩은 달걀 냄새가 나지요. 집이군요!
opening-open = 트리톤: 주군, 바다는 텅 비었고 올림포스는 웃고 있습니다. 햇빛 조금, 규조류 몇 마리. 시작은 했습니다.
opening-kelp = 트리톤: 주군, 바다는 텅 비었고 올림포스는 웃고 있습니다. 하지만 해안은 서늘하고 바위투성이라 켈프가 뿌리를 내렸습니다. 성게를 조심하세요.
opening-reef = 트리톤: 주군, 바다는 텅 비었고 올림포스는 웃고 있습니다. 남쪽 바다는 따뜻하고 맑아서 산호가 자리를 잡았습니다. 폭염과, 야망 있는 불가사리를 조심하세요.
flavor-spring = 페르세포네가 돌아왔습니다. 플랑크톤 대번식이 올 겁니다.
flavor-summer = 여름입니다. 헬리오스가 한창이라 표층수가 잔잔해집니다.
flavor-autumn = 페르세포네가 다시 저승으로 내려갑니다. 바닷물이 다시 섞이기 시작합니다.
flavor-winter = 겨울입니다. 데메테르는 토라져 있고, 폭풍이 심해를 휘젓습니다.
feed-arrived = 트리톤이 소라고둥을 붑니다: { $species } 발견! 정착할 때까지 잘 먹여 주세요.
feed-established = { $species }이(가) 완전히 자리를 잡았습니다. 올림포스가 살짝 감탄했습니다.
feed-failed = { $species }이(가) 포기하고 떠났습니다. 먹이든, 온기든, 공간이든 뭔가 모자랐습니다.
feed-collapsed = { $species }이(가) 무너지고 있습니다. 제우스가 너무 웃다가 번개를 떨어뜨렸습니다.
feed-recolonizing = { $species }을(를) 마지막 하나까지 잃었습니다. 먹이가 돌아오면 그들도 돌아올지 모릅니다.
feed-vent-opened = 대지가 흔들리고, 새 열수구가 황화물을 뿜어내기 시작합니다. 멋지군요.
feed-seep-woken = 사면이 떨리고 진흙이 갈라집니다. 천연가스가 천천히 새어 나오기 시작합니다. 앞으로 수천 년 동안 그럴 겁니다. 인내하세요, 주군.
feed-vent-sealed = 열수구를 막으셨습니다. 주민들은 썩 기쁘지 않습니다.
feed-vent-waning = 주군, 열수구 하나가 숨을 헐떡입니다. 근처에 새로 하나 흔들어 열까요?
feed-vent-died = 열수구 하나가 식어 버렸습니다. 그곳 관벌레들은 오래 버티지 못할 겁니다.
feed-storm = 형님께서 또 우리 플랑크톤에 번개를 던지십니다. (폭풍이 바닷물을 휘젓습니다.)
feed-heatwave = 헬리오스가 뽐내고 있습니다. 올여름 해양 폭염이라 멸치들이 땀을 흘립니다.
feed-stir = 해류가 요동칩니다. 깊은 곳의 영양분이 빛을 향해 떠오릅니다.
feed-seed = 철과 규산이 비처럼 내립니다. 규조류가 감사 인사를 전합니다.
feed-raise = 해저가 불쑥 솟아오릅니다. 어딘가에서 어리둥절한 넙치가 갑자기 햇볕을 쬐고 있습니다.

## Species

species-sulfur_bacteria = 황산화 세균
species-sulfur_bacteria-fact = 베기아토아(Beggiatoa) 같은 세균은 열수구 바위에 하얀 매트를 이루며, 햇빛 대신 황화수소에서 에너지를 얻습니다.
species-vent_archaea = 호열성 고세균
species-vent_archaea-fact = 어떤 열수구 미생물은 100 °C가 넘어도 잘 삽니다. 그중 메타노피루스 칸들레리(Methanopyrus kandleri)는 실험실에서 122 °C에서도 자랐습니다.
species-giant_tubeworm = 거대 관벌레
species-giant_tubeworm-fact = 리프티아 파키프틸라(Riftia pachyptila)는 입도 소화관도 없습니다. 몸속에 사는 세균이 열수구의 화학 물질을 먹이로 바꿔 줍니다.
species-vent_mussel = 열수구 홍합
species-vent_mussel-fact = 바티모디올루스(Bathymodiolus) 홍합은 아가미에 세균을 기르며 그 세균에게서 영양을 얻고, 물속의 먹이를 걸러 먹기도 합니다.
species-vent_shrimp = 열수구 새우
species-vent_shrimp-fact = 리미카리스(Rimicaris) 새우는 굴뚝에 떼 지어 몰려듭니다. 다 자라면 거의 앞을 보지 못하지만, 뜨거운 열수구의 희미한 적외선을 감지합니다.
species-pompeii_worm = 폼페이 벌레
species-pompeii_worm-fact = 알비넬라 폼페야나(Alvinella pompejana)는 뜨거운 굴뚝 벽의 관 속에 살며, 알려진 동물 중 가장 열에 강한 축에 듭니다. 등은 세균으로 된 털옷으로 덮여 있습니다.
species-vent_limpet = 열수구 삿갓조개
species-vent_limpet-fact = 열수구 삿갓조개는 바위에 낀 세균막을 갉아 먹으며, 열수구 주변을 빽빽하게 뒤덮기도 합니다.
species-yeti_crab = 예티 게
species-yeti_crab-fact = 키와(Kiwa) 예티 게는 털 난 집게다리에 세균을 기르고, 열수구 물속에서 팔을 흔들어 직접 먹이를 농사짓습니다.
species-vent_crab = 열수구 게
species-vent_crab-fact = 비토그라에아(Bythograea) 게는 태평양의 많은 열수구에서 최상위 포식자로, 관벌레의 붉은 깃털을 뜯어 먹습니다.
species-vent_eelpout = 열수구 등가시치
species-vent_eelpout-fact = 열수구 등가시치 테르마르케스 케르베루스(Thermarces cerberus)는 하데스의 저승을 지키는 머리 셋 달린 개 케르베로스에게서 이름을 땄습니다.
species-vent_octopus = 열수구 문어
species-vent_octopus-fact = 불카노크토푸스 히드로테르말리스(Vulcanoctopus hydrothermalis)는 작고 창백하며 거의 앞을 못 보는 문어로, 동태평양 해팽의 열수구 지대에서 사냥합니다.
species-squat_lobster = 쪼그리게
species-squat_lobster-fact = 무니돕시스(Munidopsis) 쪼그리게는 열수구 주변과 깊은 해저 곳곳을 뒤지며 떨어져 내려오는 건 뭐든 먹습니다.
species-methane_archaea = 메탄 먹는 고세균
species-methane_archaea-fact = ANME 고세균은 황산염 환원 세균과 작은 덩어리를 이루어 메탄을 황화물로 바꿉니다. 해저 진흙 속에서 메탄이 빠져나가기 전에 대부분을 먹어 치웁니다.
species-seep_tubeworm = 냉용수 관벌레
species-seep_tubeworm-fact = 멕시코만 냉용수의 라멜리브라키아(Lamellibrachia) 관벌레는 아주 느리게 자라서, 가장 큰 개체는 250살이 넘는 것으로 추정됩니다. 묻힌 뿌리로 진흙 속 황화물을 빨아올립니다.
species-seep_mussel = 냉용수 홍합
species-seep_mussel-fact = 바티모디올루스 칠드레시(Bathymodiolus childressi) 홍합은 아가미에 메탄 먹는 세균을 기릅니다. 사실상 천연가스로 살아가는 셈입니다.
species-seep_clam = 거대 흰 조개
species-seep_clam-fact = 베시코미드(Vesicomyid) 조개는 발을 진흙에 찔러 넣어 아가미 속 세균을 위한 황화물을 빨아들입니다. 대부분의 조개와 달리 피가 헤모글로빈 때문에 붉습니다.
species-ice_worm = 얼음 벌레
species-ice_worm-fact = 얼음 벌레는 1997년 멕시코만 해저의 메탄 얼음 둔덕을 파고드는 모습으로 발견되었으며, 그곳에서 미생물을 뜯어 먹습니다.
species-hagfish = 먹장어
species-hagfish-fact = 먹장어를 붙잡으면 0.5초도 안 되어 부피가 약 1만 배로 불어나는 점액을 뿜습니다. 그다음 몸을 매듭지어 스스로 닦아 냅니다.
species-seep_sea_star = 냉용수 불가사리
species-seep_sea_star-fact = 불가사리는 홍합 껍데기를 살짝 벌린 틈으로 자기 위를 밀어 넣어, 껍데기 안에서 홍합을 소화합니다.
species-diatoms = 규조류
species-diatoms-fact = 규조류는 규산으로 유리 껍데기를 만들며, 모두 합치면 지구에서 해마다 만들어지는 산소의 약 5분의 1을 만들어 냅니다.
species-coccolithophores = 원석조류
species-coccolithophores-fact = 원석조류는 백악 판으로 몸을 무장합니다. 영국 도버의 하얀 절벽은 대부분 이들의 옛 유해로 이루어져 있습니다.
species-dinoflagellates = 와편모조류
species-dinoflagellates-fact = 어떤 와편모조류는 건드리면 푸르게 빛나는데, 밤 파도가 반짝이는 이유가 바로 이것입니다.
species-prochlorococcus = 프로클로로코쿠스
species-prochlorococcus-fact = 프로클로로코쿠스(Prochlorococcus)는 지구에서 가장 작고 가장 많은 광합성 생물로, 약 3×10²⁷개의 세포가 있는 것으로 추정됩니다.
species-copepods = 요각류
species-copepods-fact = 쌀알만 한 작은 갑각류인 요각류는 아마 지구에서 가장 수가 많은 동물일 것입니다.
species-krill = 크릴
species-krill-fact = 남극 크릴은 수억 톤에 달해, 야생 동물 가운데 종 하나로서는 총무게가 가장 클지도 모릅니다.
species-salps = 살파
species-salps-fact = 살파는 복제체를 길게 사슬처럼 싹틔워 늘어나서, 몇 주 만에 넓은 바다에 폭발적으로 퍼질 수 있습니다.
species-anchovy = 멸치
species-anchovy-fact = 페루 멸치(안초베타)는 단일 어종으로는 세계 최대 규모의 어업을 떠받칩니다.
species-sardine = 정어리
species-sardine-fact = 해마다 겨울이면 수십억 마리의 정어리가 남아프리카 동해안을 따라 올라가는 '정어리 런'을 벌이고, 돌고래와 상어, 바닷새가 그 뒤를 쫓습니다.
species-lanternfish = 샛비늘치
species-lanternfish-fact = 샛비늘치는 밤이면 수백 미터를 올라와 먹이를 먹고 낮이면 다시 가라앉는, 지구에서 가장 큰 일일 이동을 합니다.
species-moon_jelly = 보름달물해파리
species-moon_jelly-fact = 보름달물해파리는 뇌도 심장도 피도 없지만, 물고기가 남획된 바다에서 오히려 번성합니다.
species-humboldt_squid = 훔볼트오징어
species-humboldt_squid-fact = 훔볼트오징어는 피부를 빨강과 하양으로 빠르게 번쩍이는데, 그래서 멕시코 어부들은 이들을 '붉은 악마(diablos rojos)'라고 부릅니다.
species-bluefin_tuna = 참다랑어
species-bluefin_tuna-fact = 참다랑어는 헤엄치는 근육을 주변 물보다 따뜻하게 유지합니다. 물고기로서는 드문 재주로, 덕분에 차가운 바다에서도 사냥합니다.
species-leatherback = 장수거북
species-leatherback-fact = 장수거북은 거의 해파리만 먹고 살며, 해파리를 찾아 1,000미터 넘게 잠수하기도 합니다.
species-grenadier = 민태
species-grenadier-fact = '쥐꼬리'라고도 불리는 민태류는 깊은 해저에서 가장 흔한 물고기 축에 들며, 부분적으로 냄새로 먹이를 찾습니다.
species-giant_kelp = 자이언트 켈프
species-giant_kelp-fact = 자이언트 켈프는 하루에 약 60센티미터나 자랄 수 있어, 생물 가운데 가장 빠르게 자라는 축에 듭니다.
species-sea_lettuce = 갈파래
species-sea_lettuce-fact = 갈파래는 화장지만큼 얇은 녹조류로, 잎이 세포 두 겹 두께밖에 되지 않습니다.
species-purple_urchin = 보라성게
species-purple_urchin-fact = 포식자가 없으면 보라성게는 켈프 숲을 맨 바위까지 갉아 먹어 '성게 황무지'를 만들고, 이는 수십 년 동안 이어질 수 있습니다.
species-red_abalone = 붉은 전복
species-red_abalone-fact = 전복은 껍데기 안쪽을 진주층으로 덧대는데, 이는 아주 작은 백악 타일을 벽돌과 회반죽처럼 쌓아 만든 것입니다.
species-sea_otter = 해달
species-sea_otter-fact = 해달은 지방층이 없는 대신 동물 가운데 가장 빽빽한 털을 지녀, 1제곱인치에 털이 최대 약 100만 가닥이나 됩니다.
species-sheephead = 캘리포니아 양머리놀래기
species-sheephead-fact = 캘리포니아 양머리놀래기는 모두 암컷으로 태어납니다. 가장 큰 암컷은 나중에 수컷으로 바뀌고, 몸 색깔까지 새로 바뀝니다.
species-harbor_seal = 점박이물범
species-harbor_seal-fact = 점박이물범은 잠수할 때 산소를 아끼려고 심장 박동을 평소의 약 10분의 1까지 떨어뜨릴 수 있습니다.
species-reef_coral = 조초 산호
species-reef_coral-fact = 조초 산호는 자기 세포 안에서 조류를 기르는 동물입니다. 물이 1~2도만 너무 따뜻해져도 조류를 내뱉고 하얗게 변하는데, 이것이 산호 백화입니다.
species-turf_algae = 잔디형 조류
species-turf_algae-fact = 잔디형 조류는 짧고 빨리 자라는 조류 잔디입니다. 아무것도 뜯어 먹지 않으면 어린 산호를 뒤덮어 질식시킵니다.
species-parrotfish = 비늘돔
species-parrotfish-fact = 비늘돔은 부리 같은 이빨로 산호에서 조류를 긁어내며 바위까지 갈아 먹습니다. 큰 녀석은 1년에 수백 킬로그램의 고운 흰 모래를 똥으로 내놓습니다.
species-crown_of_thorns = 악마불가사리
species-crown_of_thorns-fact = 악마불가사리는 입 밖으로 위를 밀어내 살아 있는 산호 조직을 그 자리에서 소화해 먹습니다.
species-sea_cucumber = 해삼
species-sea_cucumber-fact = 어떤 해삼은 끈적한 실이나 심지어 자기 내장을 뿜어내 몸을 지키고, 나중에 다시 길러 냅니다.
species-reef_sponge = 산호초 해면
species-reef_sponge-fact = 해면은 근육도 신경도 장기도 없는 동물입니다. 작은 구멍으로 바닷물을 빨아들여 세균과 부스러기를 걸러 먹고, 많은 해면은 몸에 고약한 맛의 화학물질을 품고 있어서 먹으려는 동물이 거의 없습니다.
species-sea_bunny = 바다토끼
species-sea_bunny-fact = 요룬나 파르바는 길이 2.5cm도 안 되는 갯민숭달팽이입니다. 토끼 귀는 물 냄새를 맡는 더듬이(후각돌기)이고, 털은 작은 막대가 박힌 돌기(카리오필리디아)이며, 복슬복슬한 꼬리는 사실 엉덩이를 빙 두른 아가미입니다. 먹이인 해면에서 독을 빌려 오기 때문에, 이 토끼는 간식이 아닙니다.
species-giant_triton = 나팔고둥
species-giant_triton-fact = 나팔고둥은 악마불가사리를 먹는 몇 안 되는 동물이며, 사람들은 수천 년 동안 그 껍데기를 나팔로 불어 왔습니다.
species-humphead_wrasse = 나폴레옹피시
species-humphead_wrasse-fact = 나폴레옹피시(혹머리놀래기)는 길이가 약 2미터까지 자라며, 독이 있는 악마불가사리를 먹는 몇 안 되는 물고기입니다.
species-reef_shark = 흑기흉상어
species-reef_shark-fact = 흑기흉상어는 아주 얕은 석호에서 사냥해서, 끝이 검은 등지느러미가 물 밖으로 튀어나오곤 합니다.
species-giant_squid = 대왕오징어
species-giant_squid-fact = 대왕오징어의 눈은 저녁 접시만 해서, 동물 가운데 가장 큽니다. 모든 오징어처럼 식도가 도넛 모양 뇌의 한가운데를 지나가기 때문에, 먹이를 잘게 잘라 먹지 않으면 최악의 두통을 각오해야 합니다.
species-elephant_seal = 북방코끼리물범
species-elephant_seal-fact = 코끼리물범은 1,500미터 넘게 잠수하는데, 내려가는 길에 낮잠을 잡니다. 푹 잠든 채 낙엽처럼 빙글빙글 가라앉지요. 바다에 있는 동안은 하루 두 시간쯤만 자고 버팁니다.
species-swordfish = 황새치
species-swordfish-fact = 황새치는 눈 옆에 난방 기관이 있어 눈과 뇌를 바닷물보다 최대 15 °C 따뜻하게 유지하고, 그래서 차가운 심해에서도 또렷하게 봅니다. 다 자라면 이빨도 비늘도 없고, 칼 하나만 남습니다.
species-mahi_mahi = 만새기
species-mahi_mahi-fact = 만새기는 바다에서 가장 빨리 자라는 물고기 중 하나로, 생후 네다섯 달이면 번식할 수 있습니다. 통나무든 떠다니는 쓰레기든 물에 뜬 것 밑이라면 어디서든 어슬렁거려서, 어부들은 만새기가 놀다 가라고 뗏목을 일부러 만들어 띄웁니다.
species-sea_lion = 캘리포니아바다사자
species-sea_lion-fact = 로넌이라는 캘리포니아바다사자는 음악 박자에 맞춰 고개를 까딱이는 법을 배웠고, 처음 듣는 노래에도 박자를 맞췄습니다. 그 전까지 과학자들은 앵무새나 사람처럼 소리를 흉내 내는 동물만 박자를 탈 수 있다고 생각했습니다.
species-sperm_whale = 향유고래
species-sperm_whale-fact = 향유고래는 동물 중에서 가장 큰 소리, 약 230데시벨의 딸깍 소리를 내고, 지구에서 가장 큰 뇌를 가졌습니다. 낮잠은 물속에 꼿꼿이 선 채로 자는데, 거대한 통나무 숲이 졸고 있는 것처럼 보입니다.
species-cuvier_beaked_whale = 민부리고래
species-cuvier_beaked_whale-fact = 민부리고래는 포유류 잠수 기록을 갖고 있습니다. 깊이 2,992미터, 그리고 한 마리는 3시간 42분 동안 물속에 머물렀습니다. 이빨은 다 자란 수컷에게만 딱 두 개 있는데, 먹는 데가 아니라 싸우는 데 씁니다.
species-blue_whale = 대왕고래
species-blue_whale-fact = 대왕고래는 지금까지 살았던 동물 중 가장 크지만, 클립만 한 크릴을 먹고 삽니다. 큰 녀석은 운 좋은 날 크릴을 16톤쯤 삼킬 수 있습니다.
species-humpback_whale = 혹등고래
species-humpback_whale-fact = 혹등고래는 거품을 나선형으로 뿜어 물고기를 그물처럼 가둔 다음, 입을 벌리고 한가운데로 솟구쳐 올라옵니다. 수컷은 긴 노래를 부르는데, 중독성 있는 신곡은 고래에서 고래로 대양 전체에 퍼지기도 합니다.
species-common_dolphin = 참돌고래
species-common_dolphin-fact = 돌고래는 뇌의 절반씩 번갈아 자면서 한쪽 눈은 뜨고 있습니다. 참돌고래는 천 마리가 넘는 거대한 무리로 다니니, 반쯤 잠든 돌고래가 정말 많은 셈입니다.
species-mako_shark = 청상아리
species-mako_shark-fact = 청상아리는 알려진 상어 중 가장 빠르고, 물 밖으로 몇 미터나 뛰어오를 수 있습니다. 어선 안으로 뛰어든 녀석도 있었는데, 어부들이 계획한 잡는 방법은 아니었습니다.
species-blue_shark = 청새리상어
species-blue_shark-fact = 청새리상어는 대양 전체를 누비며 대서양을 건너는 일도 흔합니다. 암컷의 피부는 수컷보다 두 배쯤 두꺼운데, 상어의 구애에는 깨무는 일이 많기 때문입니다.
species-great_white = 백상아리
species-great_white-fact = 백상아리는 부분적으로 온혈이라 위를 바닷물보다 14 °C쯤 따뜻하게 유지할 수 있고, 덕분에 물범을 더 빨리 소화합니다. 말하자면 몸속에 슬로 쿠커가 들어 있는 셈입니다.
species-tiger_shark = 뱀상어
species-tiger_shark-fact = 뱀상어는 거의 아무거나 먹습니다. 위 속에서 자동차 번호판과 타이어가 나왔고, 어린 뱀상어는 철새 이동 중에 지쳐 바다로 떨어진 작은 새들을 간식으로 먹습니다.
species-bottlenose_dolphin = 큰돌고래
species-bottlenose_dolphin-fact = 큰돌고래는 이름처럼 쓰이는 고유한 휘파람 소리가 있고, 20년 동안 떨어져 있던 옛 친구의 휘파람도 기억합니다. 우리 대부분은 동창회에서 그렇게 못 합니다.
species-orca = 범고래
species-orca-fact = 범고래는 물범, 상어, 돌고래, 심지어 대왕고래까지 사냥합니다. 남아프리카 앞바다에서는 포트와 스타보드라는 범고래 두 마리가 백상아리를 잡아 간만 먹었고, 백상아리들은 그 일대를 거의 떠나 버렸습니다.

## Olympus's challenges

goal-first_life-title = 점액이 있으라
goal-first_life-text = 두 번째 종을 완전히 정착시키세요.
goal-first_life-done = 생명이다! 엄밀히 말하면요. 제우스는 세균은 안 친다고 합니다. 제우스가 틀렸습니다. 광합성도 화학합성도 세균이 발명했으니까요.
goal-try_powers-title = 몸 좀 풀어 볼까
goal-try_powers-text = 대지 흔들기, 해류 휘젓기, 바다에 씨 뿌리기를 한 번씩 쓰세요.
goal-try_powers-done = 해저가 흔들리고, 해류가 휘돌고, 바다가 반짝였습니다. 암피트리테가 삼지창 좀 닦으라고 합니다.
goal-second_vent-title = 지각을 깨라
goal-second_vent-text = 열수구 두 개를 동시에 열어 두세요.
goal-second_vent-done = 열수구 둘. 실제 열수구 지대는 해령을 따라 무리 지어 있으니, 이웃끼리 꽤 편안할 겁니다.
goal-grazers-title = 뭔가를 먹는 뭔가
goal-grazers-text = 2단계 종을 아무거나 정착시키세요.
goal-grazers-done = 고리가 두 개인 먹이사슬. 하데스는 이걸 '먹이 한 쌍'이라고 부릅니다.
goal-tubeworms-title = 붉은 깃털
goal-tubeworms-text = 거대 관벌레를 정착시키세요.
goal-tubeworms-done = 관벌레는 입도 소화관도 없습니다. 먹는 일은 몸속 세균에게 맡기지요. 참으로 귀족적입니다.
goal-five-title = 소박한 바다
goal-five-text = 다섯 종을 동시에 정착시키세요.
goal-five-done = 다섯 종. 올림포스는 웃음을 멈추고 눈을 가늘게 뜨기 시작했습니다.
goal-krill-title = 크릴 등장
goal-krill-text = 크릴을 정착시키세요.
goal-krill-done = 크릴이 왔습니다. 어딘가에서 고래 한 마리가 막연한 희망을 품습니다.
goal-both-title = 두 세계
goal-both-text = 열수구에 세 종, 대양에 세 종을 정착시키세요.
goal-both-done = 햇빛과 황화물이 둘 다 주군을 위해 일합니다. 헬리오스는 자기가 이야기의 절반뿐이라 심통이 났습니다.
goal-three_vents-title = 불의 고리
goal-three_vents-text = 열수구 세 개를 동시에 열어 두세요.
goal-three_vents-done = 열수구 셋. 헤파이스토스가 누가 자기 대장간을 쓰고 있느냐고 묻습니다.
goal-faces-title = 얼굴 있는 녀석
goal-faces-text = 3단계 종을 아무거나 정착시키세요.
goal-faces-done = 포식자다! 제우스가 번개 대신 쪽지를 보내기 시작했습니다.
goal-otters-title = 해달, 부탁해
goal-otters-text = 켈프 해안에 해달을 정착시키세요.
goal-otters-done = 해달이 성게를 먹고, 성게가 켈프를 덜 먹고, 켈프가 돌아옵니다. 생태학자들은 이를 영양 단계 연쇄라 부르고, 해달은 점심이라 부릅니다.
goal-lanternfish-title = 야간 근무
goal-lanternfish-text = 샛비늘치를 정착시키세요.
goal-lanternfish-done = 샛비늘치는 밤마다 수십억 마리씩 떠오릅니다. 한때 소나 담당자들은 이들을 해저로 착각하기도 했습니다.
goal-ten-title = 제대로 된 바다
goal-ten-text = 열 종을 동시에 정착시키세요.
goal-ten-done = 열 종. 데메테르가 제자를 받으시느냐고 묻습니다.
goal-raise-title = 조경 공사
goal-raise-text = 어딘가의 해저를 융기시키세요. 새 여울은 켈프와 산호의 새 보금자리입니다.
goal-raise-done = 신화에서 주군은 코스섬 한 덩이를 떼어 거인에게 던졌고, 그것이 니시로스섬이 되었지요. 얕은 퇴는 그보다 이웃에게 친절합니다. 조지스 뱅크 같은 실제 퇴는 손꼽히는 어장입니다.
goal-triton-title = 내 이름을 딴 녀석
goal-triton-text = 산호초에 나팔고둥을 정착시키세요.
goal-triton-done = 나팔고둥이다! 악마불가사리를 먹고, 껍데기는 훌륭한 나팔이 됩니다. 제가 잘 알지요, 주군.
goal-three_gardens-title = 다섯 정원
goal-three_gardens-text = 열수구, 냉용수, 대양, 켈프 숲, 산호초에 각각 세 종씩 정착시키세요.
goal-three_gardens-done = 열수구, 냉용수, 대양, 켈프, 산호초가 모두 주군의 것입니다. 암피트리테는 이제 '우리' 바다라고 부르기 시작했습니다.
goal-fifteen-title = 북적이는 바다
goal-fifteen-text = 열다섯 종을 동시에 정착시키세요.
goal-fifteen-done = 열다섯 종. 올림포스가 공식적으로 웃음을 멈췄습니다.
goal-big_game-title = 큰 사냥감
goal-big_game-text = 아무 5단계 종이나 정착시키세요.
goal-big_game-done = 참치를 먹을 만큼 큰 녀석이 이사 왔습니다. 제우스가 아주 무심한 척, 그거 무냐고 물었습니다.
goal-leviathan-title = 리바이어던
goal-leviathan-text = 아무 6단계 동물이나 정착시키세요: 고래, 돌고래, 범고래 또는 최상위 상어.
goal-leviathan-done = 최상위 포식자가 당신의 바다에. 제우스가 아주 조용해졌습니다. 헤라 말로는 그게 질투의 소리랍니다.

## Settings screen

settings-title = 설정
settings-open = 설정
settings-done = 완료
settings-reset-tab = 이 페이지 초기화
settings-on = 켜짐
settings-off = 꺼짐
settings-tab-general = 일반
settings-tab-audio = 오디오
settings-tab-display = 화면
settings-tab-controls = 조작
settings-general-language = 언어
settings-general-autosave = 계절마다 자동 저장
settings-general-where = 설정 저장 위치:
settings-audio-master = 전체 음량
settings-audio-music = 바다 배경음
settings-audio-effects = 효과음
settings-audio-mute = 모두 음소거
settings-display-mode = 창 모드
settings-display-windowed = 창 모드
settings-display-borderless = 테두리 없는 전체 화면
settings-display-fullscreen = 전체 화면
settings-display-resolution = 창 크기
settings-display-resolution-note = 창 크기는 창 모드에서만 적용됩니다.
settings-display-vsync = 수직 동기화
settings-display-ui-scale = 인터페이스 크기
settings-camera-rotate = 카메라 회전 속도
settings-camera-zoom = 카메라 확대/축소 속도
settings-camera-pan = 카메라 이동 속도
settings-camera-invert = 세로 드래그 반전
settings-controls-press = 키를 누르세요...
settings-controls-help =
    키를 클릭한 다음 새 키를 누르세요 (Esc는 취소). 이미 쓰는 키라면 서로 바뀝니다.
    고정: 오른쪽 드래그 회전, 휠 확대/축소, 가운데 드래그 이동, Shift+클릭 계속 조준, Esc 취소 또는 설정 열기.
action-pan-forward = 앞으로 이동
action-pan-back = 뒤로 이동
action-pan-left = 왼쪽으로 이동
action-pan-right = 오른쪽으로 이동
action-rise = 카메라 위로
action-sink = 카메라 아래로
action-turn-left = 왼쪽으로 회전
action-turn-right = 오른쪽으로 회전
action-center = 구역으로 이동
action-power-1 = 지진
action-power-2 = 해류 휘젓기
action-power-3 = 바다에 씨 뿌리기
action-power-4 = 해저 융기
action-pause = 일시정지
action-speed-1 = 속도 1배
action-speed-3 = 속도 3배
action-speed-10 = 속도 10배
action-speed-30 = 속도 30배
action-overlay = 오버레이 전환
action-shallower = 더 얕게 보기
action-deeper = 더 깊게 보기
action-quicksave = 빠른 저장
action-quickload = 빠른 불러오기
action-mute = 음소거
key-space = Space

## New interface (Sea Keeper UI)

menu-kicker = 포세이돈
menu-choose = 생명이 시작될 곳을 고르세요
menu-suggested = 여기서 시작
branch-blurb-vents = 중앙 해령에서 뿜어 나오는 뜨겁고 검은 연기. 박테리아는 황화물을 먹고, 관벌레는 그 박테리아를 기릅니다.
branch-blurb-open = 햇빛 드는 푸른 바다와 떠다니는 플랑크톤. 깊은 물을 끌어올려 대번식을 먹여 살리세요.
branch-blurb-kelp = 시원하고 바위가 많은 해안의 바닷속 숲. 성게를 잘 다스리세요.
branch-blurb-seeps = 비탈의 진흙에서 천연가스가 새어 나옵니다. 느리고, 꾸준하고, 냄새가 아주 고약하죠.
branch-blurb-reef = 따뜻하고 맑고 북적이는 곳. 산호가 도시를 짓고, 폭염이 그 도시를 무너뜨립니다.
branch-energy = 에너지원: { $energy }
branch-energy-vents = 열수구의 황화물
branch-energy-open = 햇빛
branch-energy-kelp = 햇빛과 용승류
branch-energy-seeps = 진흙에서 나오는 메탄
branch-energy-reef = 햇빛과 따뜻한 물
difficulty-gentle = 쉬운 시작
difficulty-steady = 보통
difficulty-hard = 까다로움
top-glory = 영광 { $glory }
top-glory-income = 계절마다 +{ $income }
top-season = { $year }년째 { $season }
top-settled = { $count }종 정착
top-settled-sub = { $arriving }종 정착 중, { $could }종 올 수 있음
btn-layers = 레이어
btn-cutaway = 단면 보기
btn-cutaway-to = { $band }까지 자르기
power-cost = 영광 { $cost }
power-needs = 영광 { $cost } 필요
power-recharging = { $seasons }계절 후 사용 가능
aim-title = { $power }
aim-click = 클릭해서 여기에 사용 (영광 -{ $cost })
aim-cancel = Esc로 취소. Shift를 누르고 있으면 계속 조준합니다.
aim-look-earth-shake = 찾을 곳: 한가운데를 가로지르는 해령, 또는 서쪽 비탈의 희끄무레한 둔덕.
aim-look-stir-currents = 찾을 곳: 햇빛 드는 얕은 물 옆의 깊은 물.
aim-look-seed-waters = 찾을 곳: 철이나 규소가 부족한 햇빛 드는 물 (레이어로 볼 수 있어요).
aim-look-raise-seabed = 찾을 곳: 얕은 바다로 바꾸고 싶은 깊은 물.
cant-do-title = 그건 안 됩니다, 주군
hover-zone = 구역 { $x }, { $y }
hover-zone-sub = 깊이 { $depth }m, { $count }종이 사는 곳
hover-click = 클릭해서 이 구역 보기
legend-where = { $band } 층을 보는 중
legend-low = 낮음
legend-high = 높음
layer-off = 레이어 없음
layer-nitrate = 질산염 (N)
layer-iron = 철 (Fe)
layer-silica = 규산염 (Si)
layer-sulfide = 황화물 (H2S)
layer-temperature = 수온
layer-species = 선택한 종이 사는 곳
challenge-next = 다음 도전
challenge-progress = { $need } 중 { $have }
challenge-reward = 영광 +{ $reward }
challenge-more = 도전 { $count }개가 더 기다리고 있어요
tier-chip = T{ $tier }
type-producer = 햇빛 생산자
type-chemo = 화학합성
type-symbiont = 공생 숙주
type-grazer = 초식
type-scavenger = 청소부
type-predator = 포식자
food-detritus = 유기물 찌꺼기 (바다눈)
food-sulfide = 황화물
sp-scouting = 정찰 중: 좋은 계절 { $needed }번 연속 중 { $count }번
sp-settling = 정착 중: { $mvp } 이상으로 { $needed }계절 중 { $count }계절
sp-cooldown = 지금은 떠났어요. { $seasons }계절 뒤에 다시 올 수도 있어요.
sp-locked = 먹이가 먼저 정착해야 합니다.
sp-locked-tier = 큰 동물은 { $tier }단계 종이 이미 정착한 바다에만 찾아옵니다.
sp-biomass = 생물량 { $biomass } (남으려면 { $mvp } 필요)
sp-food = 먹이:
sp-food-plenty = 넉넉함 ({ $percent }%)
sp-food-some = 조금 ({ $percent }%)
sp-food-scarce = 부족 ({ $percent }%)
sp-eats = 먹이
sp-energy = { $energy }와 영양분
sp-eaten-by = 천적
sp-history = 최근 계절별 개체 수
sp-fact = 실제 사실
sp-show-map = 사는 곳 보기
codex-title = 도감
codex-sub = 이 바다의 모든 종을 단계별로 보여 줍니다. 하나를 고르면 무엇을 먹고 무엇에게 먹히는지 보입니다.
codex-close = 닫기
codex-count = { $settled }/{ $total }
codex-eats = 선택한 종의 먹이
codex-eaten-by = 선택한 종을 먹음
codex-pick = 종을 골라 자세히 보세요.
codex-details = 옆 패널에서 자세히
drawer-zone = 구역
drawer-species = 종
drawer-pick-zone = 바다의 구역을 클릭하면 물과 생물을 볼 수 있어요.
drawer-pick-species = 구역, 기록, 도감에서 종을 고르세요.
zone-title = 구역 { $x }, { $y }
zone-depth = 깊이 { $depth }m
zone-chip-vent = 활동 중인 열수구
zone-chip-seep = 용출구
zone-chip-seep-dormant = 잠든 용출구
zone-life-count = { $count }종
zone-temp = { $temp }°C
zone-water = 물
zone-life = 생물
zone-biomass = 생물량
chem-nitrate = 질산염
chem-iron = 철
chem-silica = 규산염
chem-sulfide = 황화물
chem-methane = 메탄
level-trace = 미량
level-low = 적음
level-medium = 보통
level-rich = 풍부
level-plenty = 아주 많음
log-title = 트리톤의 기록
log-empty = 아직 아무것도 없어요.
log-note = 트리톤
log-filter-all = 전체
log-filter-life = 생명
log-filter-earth = 대지
log-filter-seasons = 계절
log-filter-olympus = 올림포스
log-filter-trouble = 문제
log-when = { $year }년 { $season }
log-show-me = 보여 줘
log-about = 종 정보
log-season = { $season } 시작
log-arrived = { $species } 발견
log-established = { $species } 정착
log-failed = { $species } 떠남
log-collapsed = { $species } 급감
log-recolonizing = { $species } 전멸
log-vent-opened = 새 열수구
log-seep-woken = 용출구가 깨어남
log-vent-sealed = 열수구 봉인
log-vent-waning = 열수구 약해짐
log-vent-died = 열수구가 식음
log-storm = 폭풍
log-heatwave = 폭염
log-goal = 도전 완료: { $title } (+{ $reward })
log-stir = 해류를 휘저음
log-seed = 바다에 씨를 뿌림
log-raise = 해저를 들어 올림
guide-step = 트리톤의 조언, { $total } 중 { $n }
guide-next = 다음
guide-finish = 완료
guide-skip = 조언 건너뛰기
guide-welcome-title = 어서 오세요, 포세이돈
guide-welcome-vents = 당신의 바다는 해령의 따뜻한 열수구에서 시작합니다. 그곳의 박테리아는 황화물을 먹고 삽니다. 나머지는 모두 꾀어 와야 하고, 물고기 한 마리에게도 명령할 수 없습니다. 당신은 물을 다듬고, 생명은 스스로 정합니다.
guide-welcome-open = 당신의 바다는 규조류 몇 마리가 사는 햇빛 드는 넓은 바다에서 시작합니다. 나머지는 모두 꾀어 와야 하고, 물고기 한 마리에게도 명령할 수 없습니다. 당신은 물을 다듬고, 생명은 스스로 정합니다.
guide-welcome-kelp = 당신의 바다는 켈프가 뿌리내린 시원한 바위 해안에서 시작합니다. 나머지는 모두 꾀어 와야 하고, 물고기 한 마리에게도 명령할 수 없습니다. 당신은 물을 다듬고, 생명은 스스로 정합니다.
guide-welcome-seeps = 당신의 바다는 진흙에서 가스가 새어 나오고 미생물이 그것을 먹는 비탈에서 시작합니다. 나머지는 모두 꾀어 와야 하고, 물고기 한 마리에게도 명령할 수 없습니다. 당신은 물을 다듬고, 생명은 스스로 정합니다.
guide-welcome-reef = 당신의 바다는 산호가 자리 잡은 따뜻한 남쪽 바다에서 시작합니다. 나머지는 모두 꾀어 와야 하고, 물고기 한 마리에게도 명령할 수 없습니다. 당신은 물을 다듬고, 생명은 스스로 정합니다.
guide-power-title = 권능을 써 보세요
guide-power = 아래 막대에서 권능을 고르고(또는 숫자 키), 바다를 클릭하세요. 커서 옆 안내가 그곳에서 무슨 일이 일어나고 얼마가 드는지 알려 줍니다.
guide-speed-title = 시간을 흘려보내세요
guide-speed = 생명은 계절 단위로 움직입니다. 오른쪽 위 버튼으로 시간을 3배 이상 빠르게 하세요.
guide-scout-title = 누가 올 수 있는지 보세요
guide-scout = 도감을 열거나 옆 패널에서 종을 클릭하면, 그 종이 오기 전에 어떤 먹이가 필요한지 볼 수 있습니다.
guide-done-title = 이제 바다는 당신의 것
guide-done = 왼쪽 위의 다음 도전을 따라가세요. 트리톤의 기록이 무슨 일이 있었는지 알려 주고, 보여 줘 버튼을 누르면 그곳으로 갑니다.
## 새 권능: 이름, 설명, 오류, 소식

power-halcyon-days = 할키온의 날들
power-spring-tide = 사리
power-serpentine-vent = 사문석 열수구
power-shrug-shelf = 대륙붕 흔들기
power-aeolus-winds = 아이올로스의 바람
power-tritons-conch = 트리톤의 소라고둥
power-proteus = 프로테우스에게 묻기
power-help-halcyon-days = 할키온의 날들 (겨울에만): 7x7 구역에 한 계절 동안 폭풍이 오지 않습니다. 신화에서 아이올로스는 물총새가 된 딸 알키오네가 바다 위에 둥지를 틀 수 있도록 동지 앞뒤 14일 동안 바람을 잠재웠습니다. 다시마와 연약한 새 이주자를 지킬 때 쓰세요.
power-help-spring-tide = 사리 (그믐과 보름에만): 7x7 구역의 얕은 대륙붕을 2주 동안 조석이 강하게 뒤섞고, 깊은 바다도 조금 섞습니다. 그믐과 보름에는 해와 달이 일직선으로 당기고, 달 조석의 절반쯤 되는 해의 조석이 더해집니다. 상단 막대에서 달을 확인하세요.
power-help-serpentine-vent = 사문석 열수구: 마그마 없이 바닷물이 맨틀 암석과 반응하는 차갑고 알칼리성인 열수구를 엽니다. 블랙 스모커 출력의 3분의 1쯤이지만 절대 죽지 않습니다. 실제 로스트 시티는 12만 년 넘게 뿜어내고 있고, 가장 큰 굴뚝의 이름이 포세이돈입니다.
power-help-shrug-shelf = 대륙붕 흔들기: 대륙붕 가장자리를 겨냥해 해저 산사태를 비탈 아래로 보냅니다. 그곳 유기물 대부분과 해저 생물의 절반이 가장 깊은 이웃으로 쏟아져 청소동물의 먹이가 됩니다. 1929년 뉴펀들랜드 앞바다의 산사태는 시속 60~100km로 내달려 대서양 횡단 케이블 12개를 끊었습니다.
power-help-aeolus-winds = 아이올로스의 바람: 용승이 일어날 지도 절반을 클릭하세요. 1년 동안 바람이 그쪽 표층수를 먼바다로 밀어내고, 그 자리를 깊고 영양 많은 물이 채웁니다. 캘리포니아와 페루 앞바다처럼요. 반대쪽 절반은 덜 받습니다.
power-help-tritons-conch = 트리톤의 소라고둥: 트리톤이 5x5 구역에 두 계절 동안 건강한 산호초의 소리를 들려줍니다. 그곳에서는 창시 개체군이 좋은 계절을 두 배로 빨리 셉니다. 망가진 산호초에 건강한 산호초 소리를 틀어 주자 찾아오는 물고기가 실제로 두 배가 되었습니다.
power-help-proteus = 프로테우스에게 묻기: 포세이돈의 물범을 치는 바다의 노인은 변신하는 동안 끝까지 붙잡고 있으면 진실을 말해야 합니다. 다음 계절의 폭풍과 폭염, 곧 꺼질 열수구, 좋은 계절 한 번이면 찾아올 창시 개체군을 알려 줍니다.
err-locked = 그 권능은 아직 열리지 않았습니다
err-wrong-season = 그건 { $season }에만 됩니다
err-needs-spring-tide = 그건 그믐이나 보름에만 됩니다
err-no-slope = 옆에 진흙이 미끄러져 내려갈 더 깊은 물이 없습니다
err-vent-here = 여기는 이미 열수구가 있습니다
moon-new = 그믐 (사리)
moon-waxing = 차오르는 달
moon-full = 보름 (사리)
moon-waning = 기우는 달
feed-halcyon = 바람이 잦아듭니다. 어딘가에서 물총새가 망망대해에 둥지를 짓습니다. 물총새는 원래 그러지 않지만, 신화니까요.
feed-spring-tide = 해와 달이 함께 당깁니다. 밀물이 대륙붕을 덮고 위아래로 휘젓습니다.
feed-shrug = 대륙붕 가장자리가 무너집니다. 진흙의 강이 비탈을 굉음과 함께 내려가고, 아래의 청소동물들이 상을 차립니다.
feed-aeolus = 아이올로스가 바람 자루를 엽니다. 한쪽 해안은 1년 내내 용승하고, 다른 쪽은 삐칩니다.
feed-conch = 트리톤이 소라고둥을 붑니다. 딱총새우와 투덜대는 물고기 소리 같은데, 유생에게는 그게 집이라는 뜻입니다.
unlock-line-raise = 이제 해저 자체를 들어 올릴 수 있습니다.
unlock-line-halcyon = 아이올로스는 주군께서 아무것도 망가뜨리지 않고 권능 세 가지를 쓰신 데 감탄했습니다. 잔잔한 겨울 바다를 빌려 드린답니다.
unlock-line-spring-tide = 셀레네가 주군께서 얼마나 바다를 휘젓는지 눈여겨보았습니다. 달을 일렬로 세워 드리겠답니다.
unlock-line-serpentine = 열수구를 만드는 느린 방법을 익히셨습니다. 맨틀 암석에 바닷물을 붓고 기다리면 됩니다.
unlock-line-shrug = 깊은 곳의 누군가가 진흙을 원합니다. 들어주실 수 있습니다.
unlock-line-aeolus = 열 종이 정착했습니다. 아이올로스가 탁월풍을 1년씩 빌려 드립니다.
unlock-line-conch = 트리톤이 새 소라고둥을 찾았습니다. 나팔고둥 껍데기가 최고인데, 이 고둥은 악마불가사리도 잡아먹습니다.
unlock-line-proteus = 프로테우스가 주군의 바다를 지켜볼 만하다고 정했습니다. 꽉 붙잡으면 미래를 알려 줍니다.
feed-prophecy = 사자, 뱀, 표범으로 변한 끝에 프로테우스가 말합니다: "{ $lines }"
prophecy-no-storms = 다음 계절에는 폭풍이 없다.
prophecy-storms = 다음 계절에 폭풍이 { $count }번 온다.
prophecy-heatwave = 폭염이 온다.
prophecy-vents = 열수구 { $count }개가 두 계절 안에 꺼진다.
prophecy-arrivals = 곧 온다: { $species }.
action-power-5 = 할키온의 날들
action-power-6 = 사리
action-power-7 = 사문석 열수구
action-power-8 = 대륙붕 흔들기
action-power-9 = 아이올로스의 바람
action-power-10 = 트리톤의 소라고둥
action-power-11 = 프로테우스에게 묻기
aim-look-halcyon-days = 찾을 곳: 겨울 폭풍에 망가질 다시마나 새 이주자.
aim-look-spring-tide = 찾을 곳: 그믐이나 보름에 얕은 대륙붕 물.
aim-look-serpentine-vent = 찾을 곳: 열수구가 없는 깊은 해저 어디든. 약하니 필요한 생물 근처에 지으세요.
aim-look-shrug-shelf = 찾을 곳: 얕은 대륙붕이 깊은 바다로 떨어지는 가장자리.
aim-look-aeolus-winds = 찾을 곳: 1년 내내 풍요롭게 만들고 싶은 지도 절반.
aim-look-tritons-conch = 찾을 곳: 창시 개체군이 찾아오길 바라는 구역.
aim-look-proteus = 찾을 곳: 아무 데나. 그는 온 바다를 봅니다.
log-halcyon = 할키온의 날들
log-spring-tide = 사리
log-shrug = 대륙붕이 무너졌습니다
log-aeolus = 아이올로스의 바람이 붑니다
log-conch = 트리톤의 소라고둥
log-power-unlocked = 새 권능: { $name }
log-prophecy = 프로테우스의 예언

# Endgames and whale fall
start-whalefall = 고래 낙하
tab-whalefall = 고래 낙하
branch-whalefall = 고래 낙하
branch-blurb-whalefall = 심해 평원에 가라앉은 죽은 고래. 청소동물이 살을 발라 먹고, 벌레가 뼈를 먹고, 지방은 작은 열수구가 됩니다.
branch-energy-whalefall = 고래 사체, 그다음엔 황화물
branch-locked-whalefall = 아무 게임에서나 고래를 정착시키면 이 시작이 열립니다.
opening-whalefall = 트리톤: 주인님, 바다는 텅 비었고 올림포스는 웃고 있습니다. 주인님의 고래 한 마리가 심해 평원에 가라앉았고, 먹장어들이 벌써 오는 중입니다. 서두르시면 수십 년 동안 심해를 먹여 살릴 겁니다.
guide-welcome-whalefall = 주인님의 바다는 깊은 해저에 가라앉은 고래 사체에서 시작합니다. 처음엔 청소동물을, 그다음엔 뼈를 먹는 생물을, 그다음엔 황화물을 좋아하는 미생물 매트를 먹여 살리고, 언젠가는 뼈만 남습니다. 그 전에 해령을 흔들고 냉용수를 깨우세요.
log-whalefall = 고래 낙하
feed-whalefall = 고래 사체가 해저에 내려앉았습니다. 처음엔 청소동물, 그다음엔 뼈벌레, 그리고 수십 년 동안 황화물이 나옵니다.
log-whalefall-unlocked = 새 시작: 고래 낙하
feed-whalefall-unlocked = 첫 고래가 정착했습니다. 다음 게임부터 가라앉은 고래에서 시작할 수 있습니다.
log-endgame = 올림포스가 인정합니다: { $title } (+{ $reward })
endgame-won = 달성
triumph-kicker = 올림포스가 인정합니다
triumph-reward = 영광 +{ $reward }
triumph-laurels = 이 바다에서 엔드게임 { $total }개 중 { $count }개를 달성했습니다. 하나하나가 월계관이 되어 앞으로의 모든 게임에 시작 영광을 더해 줍니다.
triumph-continue = 계속 다스리기
menu-laurels = 월계관: { $count }개 (시작 영광 +{ $glory })
log-laurels = 주인님의 월계관: { $count }개, 시작 영광 +{ $glory }.

species-whalefall_bacteria = 뼈 매트 세균
species-whalefall_bacteria-fact = 고래 뼈대는 무게의 최대 60%가 지방입니다. 세균이 그 지방을 분해하며 황화물을 내놓아, 뼈를 수십 년 동안 작동하는 아주 작은 열수구로 바꿉니다.
species-osedax = 뼈먹는벌레
species-osedax-fact = 오세닥스 벌레는 입도 장도 없습니다. 산을 내뿜는 뿌리로 고래 뼈를 파고들고, 암컷은 현미경으로나 보이는 난쟁이 수컷 수십 마리를 몸속에 데리고 삽니다.
species-whalefall_amphipod = 청소부 단각류
species-whalefall_amphipod-fact = 청소동물은 갓 가라앉은 고래 사체를 몇 시간 만에 찾아내 하루에 수십 킬로그램의 살을 발라 먹습니다. 단각류는 수천 마리씩 떼로 몰려옵니다.
species-whalefall_mussel = 고래 낙하 홍합
species-whalefall_mussel-fact = 고래 뼈 위의 작은 이다스 홍합은 열수구와 냉용수 홍합의 가까운 친척입니다. 이 홍합들이 심해 곳곳으로 퍼질 때 고래 낙하를 징검다리로 썼을지도 모릅니다.
species-king_crab = 심해 왕게
species-king_crab-fact = 왕게는 소라게에서 진화했습니다. 진화는 적어도 다섯 번 따로따로 무언가를 게로 만들었는데, 생물학자들은 이를 게화(carcinization)라고 부릅니다.
species-sleeper_shark = 잠꾸러기상어
species-sleeper_shark-fact = 잠꾸러기상어의 일종인 그린란드상어는 시속 3km도 안 되는 속도로 헤엄치고 약 400년을 살 수도 있습니다. 과학자들은 눈 수정체 속 방사성 탄소로 나이를 쟀습니다.
endgame-abyssal_hunter-title = 심연의 사냥꾼
endgame-abyssal_hunter-text = 지구에서 가장 깊이 잠수하는 향유고래와 민부리고래를 정착시키세요.
endgame-abyssal_hunter-done = 올림포스가 심해를 인정합니다. 한 민부리고래는 2,992미터까지 잠수한 기록이 있고, 다른 한 마리는 3시간 42분 동안 물속에 있었습니다. 제우스는 자기 연설 한 번 하는 동안도 숨을 못 참습니다.
endgame-ocean_giant-title = 대양의 거인
endgame-ocean_giant-text = 먼바다에 대형 고래(대왕고래나 혹등고래)와 참돌고래를 정착시키세요.
endgame-ocean_giant-done = 올림포스가 먼바다를 인정합니다. 대왕고래는 지금까지 살았던 것으로 알려진 동물 가운데 가장 크고 어떤 공룡보다도 크지만, 클립만 한 동물을 먹고 삽니다. 제우스는 더 이상 자기를 큰 분이라고 부르지 않습니다.
endgame-coastal_ruler-title = 해안의 지배자
endgame-coastal_ruler-text = 해안에 백상아리와 큰돌고래를 정착시키세요.
endgame-coastal_ruler-done = 올림포스가 해안을 인정합니다. 큰돌고래는 저마다 이름처럼 쓰이는 고유한 휘파람 소리가 있어서, 다른 돌고래가 그 소리를 흉내 내면 대답합니다. 제우스는 돌고래들이 자기 이름도 하나 지어 뒀을 거라고 의심합니다.
endgame-orca_capstone-title = 바다의 늑대
endgame-orca_capstone-text = 모든 경로(심해, 먼바다, 해안)에 다른 최상위 포식자가 정착한 상태에서 범고래를 정착시키세요.
endgame-orca_capstone-done = 올림포스가 손을 듭니다. 남아프리카 앞바다에서는 포트와 스타보드라는 범고래 두 마리가 간을 먹으려고 백상아리를 사냥하고, 상어들은 그 바다를 떠났습니다. 제우스도 그 바다를 떠났습니다.
