# Sea Keeper: العربية (Arabic)

language-name = العربية

## Main menu

menu-title = SEA KEEPER
menu-intro = البحر خاوٍ، وأوليمبوس يضحك. لا تستطيع أن تأمر سمكة واحدة، لكنك تستطيع أن تهزّ قاع البحر، وتحرّك التيارات، وتبذر الماء. هيّئ الظروف، وستأتي الحياة.
menu-controls =
    السحب بالزر الأيمن: تدوير  |  العجلة: تكبير  |  { $pan }: تحريك  |  { $updown }: صعود/نزول  |  { $turn }: التفاف
    ⁦{ $powers }⁩ القوى  |  Esc إلغاء  |  { $pause } إيقاف مؤقت  |  ⁦{ $speed }⁩ السرعة  |  { $overlay } الطبقات
    { $slice } شريحة العمق  |  { $saveload } حفظ/تحميل  |  { $mute } كتم الصوت
menu-continue = تابع

## Starting branches

start-vents = المنافس الحرارية
start-seeps = النزّ البارد
start-open = المحيط المفتوح
start-kelp = غابة عشب البحر
start-reef = الشعاب المرجانية

## Map size (new-game menu)

map-size = حجم الخريطة
map-size-classic = كلاسيكي
map-size-medium = متوسط
map-size-large = كبير
map-size-huge = هائل
map-specs = المواصفات المقترحة: معالج بـ { $cores } أنوية، وذاكرة { $ram } غيغابايت، و{ $gpu }.
map-gpu-integrated = رسوميات مدمجة
map-gpu-dedicated = رسوميات بمستوى GTX 1060 أو RX 580 أو Apple M1
map-specs-note = هذه تقديرات. الخرائط الأكبر تحتاج غالبًا إلى معالج أسرع.

## Codex tabs

tab-vents = المنافس
tab-seeps = النزّ
tab-open = المحيط
tab-kelp = عشب البحر
tab-reef = الشعاب

## Branch names inside sentences

branch-vents = المنافس الحرارية
branch-seeps = النزّ البارد
branch-open = المحيط المفتوح
branch-kelp = غابة عشب البحر
branch-reef = الشعاب المرجانية

## HUD

hud-codex = الموسوعة
speed-mult = ×{ $mult }
## Seasons

season-spring = الربيع
season-summer = الصيف
season-autumn = الخريف
season-winter = الشتاء

## Depth bands

band-sunlit = المنطقة المضيئة
band-twilight = منطقة الشفق
band-midnight = منطقة منتصف الليل
band-abyss = اللُّجّة
band-seafloor = قاع البحر
view-surface = السطح
view-twilight = منطقة الشفق
view-midnight = منطقة منتصف الليل
view-abyss = اللُّجّة

## Overlays

## Powers

power-earth-shake = زلزلة الأرض
power-stir-currents = تحريك التيارات
power-seed-waters = بذر المياه
power-raise-seabed = رفع القاع
power-help-earth-shake = زلزلة الأرض: ترفع قاع البحر وتفتح منفسًا حراريًا مائيًا، أو تسدّ منفسًا إذا صوّبت نحوه. تغذّي المنافس حياةً كيميائية التخليق عقودًا ثم تخبو. تتجمع المنافس الحقيقية على امتداد حيود منتصف المحيط، فجرّب قرب الحيد. وإن زلزلت تلًّا شاحبًا على المنحدر الغربي أيقظت نزًّا باردًا: ميثانًا بطيئًا لا ينضب.
power-help-stir-currents = تحريك التيارات: تقوّي صعود المياه العميقة في رقعة 5x5 لمدة فصلين. يصعد الماء العميق البارد الغني نحو الضوء، وتتبعه العوالق. وعلى الساحل الضحل يغذّي عشب البحر.
power-help-seed-waters = بذر المياه: تنثر الحديد والسيليكا، مثل الرماد البركاني أو غبار الصحراء، على رقعة 3x3. تحتاج الدياتومات إلى الاثنين، والحديد هو المكوّن الناقص في كثير من المحيط الحقيقي.
power-help-raise-seabed = رفع القاع: ترفع قاع البحر إلى نصف عمقه (والجوار بمقدار الربع). باهظة الثمن، لكنها تصنع ضحاضح جديدة يستوطنها عشب البحر والمرجان وثعالب البحر. الضفاف الضحلة من أغنى مصايد الأسماك على الأرض.

## Why a power failed

err-not-enough-glory = المجد لا يكفي ({ $have } من { $need })
err-cooldown =
    { $ticks ->
        [one] ما زالت تُشحن (بقي أسبوع)
        [two] ما زالت تُشحن (بقي أسبوعان)
        [few] ما زالت تُشحن (بقيت { $ticks } أسابيع)
        [many] ما زالت تُشحن (بقي { $ticks } أسبوعًا)
       *[other] ما زالت تُشحن (بقي { $ticks } أسبوع)
    }
err-out-of-bounds = هذا العمود خارج الخريطة
err-no-sunlit-water = لا ينجح البذر إلا حيث يوجد ماء يصله ضوء الشمس
err-already-shallow = القاع هنا مرتفع بالفعل إلى أقصى ما يرفعه بوسيدون

## Olympus's challenges

goals-all-done = أُنجزت كل التحديات. نفدت أفكار أوليمبوس، وهو بصراحة يشعر ببعض الغيرة.
goal-line = * { $title } (+{ $reward }): { $text }

## Codex and species page

state-locked = مقفل
state-eligible = قد يصل
state-establishing = يستقر
state-established = مستوطن
state-cooldown = رحل، وقد يعود
info-nobody-yet = لا أحد بعد
info-lives-in = يعيش في: { $bands }، من { $low } إلى { $high } °م
info-on-vent = ، على منفس
info-near-vent =
    { $zones ->
        [one] ، في حدود منطقة واحدة من منفس
        [two] ، في حدود منطقتين من منفس
        [few] ، في حدود { $zones } مناطق من منفس
        [many] ، في حدود { $zones } منطقة من منفس
       *[other] ، في حدود { $zones } منطقة من منفس
    }
list-sep = ،{" "}
food-symbiont = الكبريتيد، عبر بكتيريا تعيش داخله
energy-light = الضوء
energy-sulfide = الكبريتيد
energy-methane = الميثان

## Zone inspector

zone-empty = فارغة
## Saves

save-done = تم الحفظ. حتى الآلهة تحب نقاط الحفظ.
save-failed = تعذّر الحفظ: { $error }
load-done = تم التحميل. البحر يتذكّر.
load-failed = تعذّر التحميل: { $error }
load-none = لا يوجد حفظ سريع بعد. اضغط { $key } للحفظ.
welcome-back = أهلًا بعودتك يا مولاي. استمر البحر من دونك، في الغالب.

## Triton's feed

opening-vents = تريتون: مولاي، البحر خاوٍ وأوليمبوس يضحك. على الأقل المنفس على الحيد دافئ، وقد سكنته البكتيريا.
opening-seeps = تريتون: مولاي، البحر خاوٍ وأوليمبوس يضحك. هناك على المنحدر يتسرّب الغاز الطبيعي من الطين، والميكروبات تأكله. بطيء، ثابت، ورائحته كالبيض الفاسد. إنه البيت!
opening-open = تريتون: مولاي، البحر خاوٍ وأوليمبوس يضحك. قليل من ضوء الشمس، وبضع دياتومات. إنها بداية.
opening-kelp = تريتون: مولاي، البحر خاوٍ وأوليمبوس يضحك. لكن الساحل بارد صخري، وقد ثبت عشب البحر. احذر قنافذ البحر.
opening-reef = تريتون: مولاي، البحر خاوٍ وأوليمبوس يضحك. في الجنوب الماء دافئ صافٍ، وقد استقر المرجان. احذر موجات الحر، ونجوم البحر الطموحة.
flavor-spring = عادت بيرسيفوني. توقّع ازدهار العوالق.
flavor-summer = الصيف. هيليوس في كامل قوته، والماء السطحي يسكن.
flavor-autumn = بيرسيفوني تنزل من جديد. يبدأ الماء يختلط مرة أخرى.
flavor-winter = الشتاء. ديميتر غاضبة، والعواصف تقلّب الأعماق.
feed-arrived = تريتون ينفخ في المحارة: شوهد { $species }! أطعمها حتى تستقر.
feed-established = استقر { $species } كأنه في بيته. أوليمبوس معجب قليلًا.
feed-failed = استسلم { $species } ورحل. كان ينقصه شيء: الغذاء أو الدفء أو المكان.
feed-collapsed = { $species } ينهار. زيوس يضحك حتى أسقط صاعقته.
feed-recolonizing = فقدنا آخر فرد من { $species }. قد يعود إذا عاد الغذاء.
feed-vent-opened = تهتز الأرض، ويبدأ منفس جديد ينفث الكبريتيد. جميل.
feed-seep-woken = يرتجف المنحدر ويتشقق الطين. يبدأ الغاز الطبيعي بالتسرّب، ببطء، كما سيفعل آلاف السنين. صبرًا يا مولاي.
feed-vent-sealed = سددتَ منفسًا. سكانه ليسوا سعداء.
feed-vent-waning = مولاي، منفس يلهث. أنزلزل منفسًا جديدًا بالقرب منه؟
feed-vent-died = برد أحد المنافس. ديدانه الأنبوبية لن تصمد طويلًا.
feed-storm = أخوك يرمي البرق على عوالقنا مرة أخرى. (عاصفة تقلّب الماء.)
feed-heatwave = هيليوس يتباهى. موجة حر بحرية هذا الصيف، والأنشوفة تتصبّب عرقًا.
feed-stir = تضطرب التيارات. تصعد المغذيات العميقة نحو الضوء.
feed-seed = يتساقط الحديد والسيليكا كالمطر. الدياتومات ترسل شكرها.
feed-raise = يرتفع القاع. في مكان ما، سمكة مفلطحة حائرة تجد نفسها فجأة تحت الشمس.

## Species

species-sulfur_bacteria = بكتيريا مؤكسدة للكبريت
species-sulfur_bacteria-fact = بكتيريا مثل Beggiatoa تكوّن حُصُرًا بيضاء على صخور المنافس، وتستمد طاقتها من كبريتيد الهيدروجين بدلًا من ضوء الشمس.
species-vent_archaea = عتائق محبة للحرارة
species-vent_archaea-fact = تزدهر بعض ميكروبات المنافس فوق 100 °م. وقد نما أحدها، Methanopyrus kandleri، عند 122 °م في المختبر.
species-giant_tubeworm = الدودة الأنبوبية العملاقة
species-giant_tubeworm-fact = ليس لدودة Riftia pachyptila فم ولا أمعاء. البكتيريا التي تعيش داخل جسمها تحوّل مواد المنفس الكيميائية إلى غذاء لها.
species-vent_mussel = بلح بحر المنافس
species-vent_mussel-fact = يحتفظ بلح البحر Bathymodiolus ببكتيريا في خياشيمه تغذيه، ويظل قادرًا على ترشيح الطعام من الماء أيضًا.
species-vent_shrimp = روبيان المنافس
species-vent_shrimp-fact = يحتشد روبيان Rimicaris على المداخن. يكاد يكون أعمى في البلوغ، لكنه يحسّ بالوهج الخافت للأشعة تحت الحمراء من المنافس الساخنة.
species-pompeii_worm = دودة بومبي
species-pompeii_worm-fact = تعيش Alvinella pompejana في أنابيب على جدران المداخن الساخنة، وهي من أشد الحيوانات المعروفة تحمّلًا للحرارة. يغطي ظهرها فرو من البكتيريا.
species-vent_limpet = بطلينوس المنافس
species-vent_limpet-fact = يكشط بطلينوس المنافس أغشية البكتيريا عن الصخور، وقد يفرش الأسطح حول المنفس فرشًا.
species-yeti_crab = سلطعون اليتي
species-yeti_crab-fact = يزرع سلطعون اليتي Kiwa البكتيريا على أذرعه المشعرة ويلوّح بها في ماء المنفس ليزرع طعامه بنفسه.
species-vent_crab = سلطعون المنافس
species-vent_crab-fact = سلطعون Bythograea هو المفترس الأعلى في كثير من منافس المحيط الهادئ، يقضم الريش الأحمر للديدان الأنبوبية.
species-vent_eelpout = سمكة الحنكليس المنفسية
species-vent_eelpout-fact = سُمّيت سمكة Thermarces cerberus باسم سربيروس، الكلب ذي الرؤوس الثلاثة الذي يحرس عالم هاديس السفلي.
species-vent_octopus = أخطبوط المنافس
species-vent_octopus-fact = Vulcanoctopus hydrothermalis أخطبوط صغير شاحب يكاد يكون أعمى، يصطاد في حقول المنافس على مرتفع شرق المحيط الهادئ.
species-squat_lobster = الكركند القرفصائي
species-squat_lobster-fact = يقتات الكركند القرفصائي Munidopsis على البقايا حول المنافس وعبر قاع البحر العميق، ويأكل كل ما يهبط إليه.
species-methane_archaea = عتائق آكلة للميثان
species-methane_archaea-fact = تتعاون عتائق ANME مع بكتيريا مختزلة للكبريتات في كتل دقيقة تحوّل الميثان إلى كبريتيد. وفي طين القاع تأكل معظم الميثان قبل أن يفلت.
species-seep_tubeworm = دودة النزّ الأنبوبية
species-seep_tubeworm-fact = تنمو ديدان Lamellibrachia في نزّ خليج المكسيك ببطء شديد حتى يُعتقد أن أكبرها تجاوز 250 عامًا. تسحب جذورها المدفونة الكبريتيد من الطين.
species-seep_mussel = بلح بحر النزّ
species-seep_mussel-fact = يحتفظ بلح البحر Bathymodiolus childressi ببكتيريا آكلة للميثان في خياشيمه. أي إنه يعمل بالغاز الطبيعي فعليًا.
species-seep_clam = المحار الأبيض العملاق
species-seep_clam-fact = يغرس محار Vesicomyidae قدمه في الطين ليمتص الكبريتيد لبكتيريا خياشيمه. وعلى خلاف معظم المحار، دمه أحمر بالهيموغلوبين.
species-ice_worm = دودة الجليد
species-ice_worm-fact = اكتُشفت ديدان الجليد عام 1997 وهي تحفر في أكوام جليد الميثان على قاع خليج المكسيك، حيث ترعى الميكروبات.
species-hagfish = الجريث المخاطي
species-hagfish-fact = أمسك الجريث المخاطي فيُطلق مخاطًا ينتفخ إلى نحو 10,000 ضعف حجمه في أقل من نصف ثانية. ثم يعقد نفسه عقدة ليمسح جسمه.
species-seep_sea_star = نجم بحر النزّ
species-seep_sea_star-fact = تأكل نجوم البحر بلح البحر بفتح صدفته شقًّا صغيرًا، ثم تدفع معدتها إلى داخلها وتهضمه في صدفته.
species-diatoms = الدياتومات
species-diatoms-fact = تبني الدياتومات أصدافًا زجاجية من السيليكا، وتنتج مجتمعةً نحو خُمس الأكسجين المنتج على الأرض كل عام.
species-coccolithophores = الكوكوليثات
species-coccolithophores-fact = تتدرّع الكوكوليثات بصفائح من الطباشير. ومنحدرات دوفر البيضاء مصنوعة في معظمها من بقاياها القديمة.
species-dinoflagellates = السوطيات الدوّارة
species-dinoflagellates-fact = تتوهج بعض السوطيات الدوّارة بالأزرق حين تُزعج، وهذا ما يجعل الأمواج تتلألأ ليلًا.
species-prochlorococcus = بروكلوروكوكس
species-prochlorococcus-fact = Prochlorococcus أصغر كائن ضوئي التخليق وأكثرها عددًا على الأرض، بنحو 3×10²⁷ خلية.
species-copepods = مجدافيات الأرجل
species-copepods-fact = مجدافيات الأرجل قشريات دقيقة بحجم حبة الأرز، وقد تكون أكثر الحيوانات عددًا على الأرض.
species-krill = الكريل
species-krill-fact = قد يكون كريل القطب الجنوبي أكبر نوع حيواني بري من حيث الوزن الإجمالي: مئات ملايين الأطنان.
species-salps = السالبيات
species-salps-fact = تتبرعم السالبيات سلاسل طويلة من المستنسخات، فيمكن لسربها أن ينفجر عبر مساحات شاسعة من المحيط في أسابيع.
species-anchovy = الأنشوفة
species-anchovy-fact = تدعم الأنشوفة البيروفية واحدة من أكبر مصايد النوع الواحد على الأرض.
species-sardine = السردين
species-sardine-fact = في كل شتاء تصعد مليارات السردين على امتداد الساحل الشرقي لجنوب أفريقيا في «هجرة السردين»، تطاردها الدلافين وأسماك القرش والطيور البحرية.
species-lanternfish = سمك الفانوس
species-lanternfish-fact = يقوم سمك الفانوس بأكبر هجرة يومية على الأرض، إذ يصعد مئات الأمتار ليتغذى ليلًا ويغوص نهارًا.
species-moon_jelly = قنديل القمر
species-moon_jelly-fact = ليس لقنديل القمر دماغ ولا قلب ولا دم، ومع ذلك يزدهر في البحار التي استُنزفت أسماكها.
species-humboldt_squid = حبار همبولت
species-humboldt_squid-fact = يومض جلد حبار همبولت بالأحمر والأبيض بأنماط سريعة، ولهذا يسميه الصيادون المكسيكيون diablos rojos، أي الشياطين الحمر.
species-bluefin_tuna = التونة زرقاء الزعانف
species-bluefin_tuna-fact = تُبقي التونة زرقاء الزعانف عضلات السباحة أدفأ من الماء حولها، وهي حيلة نادرة بين الأسماك تتيح لها الصيد في البحار الباردة.
species-leatherback = السلحفاة جلدية الظهر
species-leatherback-fact = تعيش السلحفاة جلدية الظهر على قناديل البحر تقريبًا وحدها، وتستطيع الغوص أعمق من 1,000 متر لتجدها.
species-grenadier = سمك الغرينادير
species-grenadier-fact = سمك الغرينادير، ويسمى أيضًا ذيل الجرذ، من أكثر الأسماك وفرة في قاع البحر العميق، ويجد طعامه جزئيًا بالشم.
species-giant_kelp = عشب البحر العملاق
species-giant_kelp-fact = يمكن أن ينمو عشب البحر العملاق نحو 60 سنتيمترًا في يوم واحد، وهو من أسرع معدلات النمو بين الكائنات الحية.
species-sea_lettuce = خس البحر
species-sea_lettuce-fact = خس البحر طحلب أخضر رقيق كالمناديل الورقية: صفائحه بسمك خليتين فقط.
species-purple_urchin = قنفذ البحر الأرجواني
species-purple_urchin-fact = حين لا تكون هناك مفترسات، يمكن لقنافذ البحر الأرجوانية أن تجزّ غابة عشب البحر حتى الصخر العاري، فتصنع «قفار القنافذ» التي قد تدوم عقودًا.
species-red_abalone = أذن البحر الحمراء
species-red_abalone-fact = تبطّن أذن البحر أصدافها بعرق اللؤلؤ، المبني من بلاطات مجهرية من الطباشير مرصوصة كالطوب والملاط.
species-sea_otter = ثعلب البحر
species-sea_otter-fact = لثعلب البحر أكثف فراء بين الحيوانات، حتى نحو مليون شعرة في البوصة المربعة، لأنه بلا طبقة دهن.
species-sheephead = سمكة رأس الكبش الكاليفورنية
species-sheephead-fact = تولد أسماك رأس الكبش الكاليفورنية كلها إناثًا. ثم تتحول أكبر الإناث إلى ذكور، بألوان جديدة أيضًا.
species-harbor_seal = فقمة الموانئ
species-harbor_seal-fact = حين تغوص فقمة الموانئ يمكن أن ينخفض نبض قلبها إلى نحو عُشر معدله في الراحة لتوفير الأكسجين.
species-reef_coral = المرجان الباني للشعاب
species-reef_coral-fact = مرجان الشعاب حيوانات تزرع الطحالب داخل خلاياها. وفي ماء أدفأ من اللازم بدرجة أو درجتين تطرد الطحالب وتبيضّ، وهذا هو ابيضاض المرجان.
species-turf_algae = طحالب العشب
species-turf_algae-fact = طحالب العشب مروج قصيرة سريعة النمو. إن لم يرعها شيء خنقت المرجان الصغير.
species-parrotfish = سمك الببغاء
species-parrotfish-fact = يكشط سمك الببغاء الطحالب عن المرجان بأسنان كالمنقار ويطحن الصخر معها. والكبير منه قد يُخرج مئات الكيلوغرامات من الرمل الأبيض الناعم في السنة.
species-crown_of_thorns = نجم البحر تاج الشوك
species-crown_of_thorns-fact = يأكل نجم البحر تاج الشوك المرجان بدفع معدته خارج فمه وهضم النسيج الحي في مكانه.
species-sea_cucumber = خيار البحر
species-sea_cucumber-fact = يدافع بعض خيار البحر عن نفسه بقذف خيوط لزجة، بل وأحشائه، ثم يعيد إنباتها.
species-reef_sponge = إسفنج الشعاب
species-reef_sponge-fact = الإسفنج حيوانات بلا عضلات ولا أعصاب ولا أعضاء. تضخ ماء البحر عبر مسام دقيقة وتصفّي منه البكتيريا والفتات، وكثير منها يملأ جسمه بمواد كريهة الطعم، فلا يكاد يأكلها شيء.
species-sea_bunny = أرنب البحر الصغير
species-sea_bunny-fact = جورونا بارفا بزاقة بحرية طولها أقل من 2.5 سم. أذناها الأرنبيتان قرنا شمّ يشمّان الماء، وفروها كومة من نتوءات صغيرة مرصّعة بالعصيّ تُسمّى الكاريوفيليديا، وذيلها المنفوش حلقة من الخياشيم حول مؤخرتها. تستعير السموم من الإسفنج الذي تأكله، فهذا الأرنب ليس وجبة خفيفة.
species-giant_triton = البوق العملاق
species-giant_triton-fact = البوق العملاق من الحيوانات القليلة التي تأكل نجم البحر تاج الشوك، وقد نفخ الناس في صدفته كالبوق منذ آلاف السنين.
species-humphead_wrasse = سمكة نابليون
species-humphead_wrasse-fact = قد يبلغ طول سمكة نابليون نحو مترين، وهي من الأسماك القليلة التي تأكل نجم البحر تاج الشوك السام.
species-reef_shark = قرش الشعاب أسود الطرف
species-reef_shark-fact = يصطاد قرش الشعاب أسود الطرف في بحيرات ضحلة جدًا حتى إن زعانفه الظهرية سوداء الأطراف كثيرًا ما تبرز فوق الماء.
species-giant_squid = الحبار العملاق
species-giant_squid-fact = عينا الحبار العملاق بحجم طبق العشاء، وهما الأكبر بين كل الحيوانات. وكسائر الحبار، يمر مريئه في وسط دماغه الذي يشبه الكعكة المثقوبة، فعليه أن يقطع كل وجبة لقيمات صغيرة وإلا خاطر بأسوأ صداع ممكن.
species-elephant_seal = فقمة الفيل الشمالية
species-elephant_seal-fact = تغوص فقمات الفيل إلى أعمق من 1500 متر وتأخذ قيلولتها في طريق النزول، فتدور كورقة شجر تسقط وهي غارقة في النوم. وفي البحر تكتفي بنحو ساعتين من النوم يوميًا.
species-swordfish = سمك أبو سيف
species-swordfish-fact = لدى سمك أبو سيف عضو تدفئة بجوار عينيه يبقي عينيه ودماغه أدفأ من الماء بما يصل إلى 15 °C، فيرى بوضوح في برد الأعماق. أما البالغ منه فلا أسنان له ولا حراشف، السيف وحده.
species-mahi_mahi = سمك الدورادو
species-mahi_mahi-fact = الدورادو من أسرع الأسماك نموًا في البحر، ويستطيع التكاثر وهو في شهره الرابع أو الخامس. ويحب التسكع تحت أي شيء طافٍ، من جذوع الأشجار إلى القمامة العائمة، لذا يبني الصيادون له طوافات خصيصًا ليتسكع تحتها.
species-sea_lion = أسد البحر الكاليفورني
species-sea_lion-fact = تعلمت أنثى أسد بحر كاليفورني اسمها رونان أن تهز رأسها على إيقاع الموسيقى، حتى مع أغانٍ لم تسمعها من قبل. وحتى ذلك الحين كان العلماء يظنون أن ضبط الإيقاع حكر على المقلِّدين الصوتيين مثل الببغاوات والبشر.
species-sperm_whale = حوت العنبر
species-sperm_whale-fact = يصدر حوت العنبر أعلى صوت بين كل الحيوانات، طقطقات تبلغ نحو 230 ديسيبل، ويملك أكبر دماغ على الأرض. وينام قيلولته معلقًا في الماء بوضع عمودي، كغابة من جذوع هائلة تغفو.
species-cuvier_beaked_whale = حوت كوفييه المنقاري
species-cuvier_beaked_whale-fact = يحمل حوت كوفييه المنقاري أرقام الغوص القياسية بين الثدييات: عمق 2992 مترًا، وبقي أحدها تحت الماء 3 ساعات و42 دقيقة. ولا أسنان إلا للذكور البالغة، سنّان فقط، تستعملهما للقتال لا للأكل.
species-blue_whale = الحوت الأزرق
species-blue_whale-fact = الحوت الأزرق أضخم حيوان عاش على الإطلاق، ومع ذلك يقتات على الكريل الذي لا يتجاوز حجم مشبك الورق. ويستطيع حوت كبير أن يبتلع نحو 16 طنًا منه في يوم موفق.
species-humpback_whale = الحوت الأحدب
species-humpback_whale-fact = ينفث الحوت الأحدب دوامات من الفقاعات تحبس السمك كشبكة، ثم يندفع صاعدًا عبر وسطها فاتحًا فمه. ويغني الذكور أغاني طويلة، وقد تنتقل أغنية جديدة جذابة من حوت إلى حوت عبر محيط بأكمله.
species-common_dolphin = الدلفين الشائع
species-common_dolphin-fact = تنام الدلافين بنصف دماغها في كل مرة، مبقية إحدى عينيها مفتوحة. وتسافر الدلافين الشائعة في أسراب ضخمة تزيد على الألف، أي عدد هائل من الدلافين نصف النائمة.
species-mako_shark = قرش الماكو قصير الزعانف
species-mako_shark-fact = قرش الماكو أسرع القروش المعروفة، ويستطيع القفز عدة أمتار خارج الماء. وقد هبط بعضها داخل قوارب الصيد، وهذه ليست الطريقة التي خطط بها الصيادون لاصطياده.
species-blue_shark = القرش الأزرق
species-blue_shark-fact = يجوب القرش الأزرق أحواض المحيطات كلها، وكثيرًا ما يعبر الأطلسي. وجلد الإناث أسمك من جلد الذكور بنحو الضعف، لأن مغازلة القروش تتضمن الكثير من العض.
species-great_white = القرش الأبيض الكبير
species-great_white-fact = القرش الأبيض الكبير دافئ الدم جزئيًا، ويستطيع إبقاء معدته أدفأ من البحر بنحو 14 °C، فيهضم الفقمة أسرع. أي أن لديه قدر طهي بطيء مدمجًا.
species-tiger_shark = قرش النمر
species-tiger_shark-fact = يأكل قرش النمر كل شيء تقريبًا. فقد وُجدت في معدته لوحات سيارات وإطارات، وتتسلى صغاره بالطيور المغردة المنهكة التي تسقط في البحر أثناء هجرتها.
species-bottlenose_dolphin = الدلفين قاروري الأنف
species-bottlenose_dolphin-fact = للدلافين قارورية الأنف صفرات مميزة تعمل كالأسماء، وهي تتذكر صفرات رفاقها القدامى بعد 20 عامًا من الفراق. ومعظمنا لا يقدر على ذلك في لقاء دفعة المدرسة.
species-orca = الأوركا
species-orca-fact = تصطاد الأوركا الفقمات والقروش والدلافين وحتى الحيتان الزرقاء. وقبالة جنوب أفريقيا تقتل أوركتان اسمهما بورت وستاربورد أسماك القرش الأبيض الكبير ولا تأكلان منها إلا الكبد، وقد رحلت القروش البيضاء عن المنطقة تقريبًا.

## Olympus's challenges

goal-first_life-title = ليكن مخاط
goal-first_life-text = اجعل نوعًا ثانيًا يستقر نهائيًا.
goal-first_life-done = حياة! تقنيًا. يقول زيوس إن البكتيريا لا تُحسب. زيوس مخطئ: هي التي اخترعت التخليق الضوئي والتخليق الكيميائي.
goal-try_powers-title = إحماء العضلات
goal-try_powers-text = استخدم زلزلة الأرض وتحريك التيارات وبذر المياه مرة لكل منها.
goal-try_powers-done = اهتز القاع، واضطربت التيارات، وتلألأ الماء. أمفيتريت تطلب منك أن تمسح رمحك الثلاثي.
goal-second_vent-title = شقّ القشرة
goal-second_vent-text = اجعل منفسين مفتوحين في الوقت نفسه.
goal-second_vent-done = منفسان. حقول المنافس الحقيقية تتجمع على امتداد الحيود، فسيشعر الجيران كأنهم في بيتهم.
goal-grazers-title = شيء يأكل شيئًا
goal-grazers-text = وطّن أي نوع من المستوى 2.
goal-grazers-done = سلسلة غذائية من حلقتين. يسميها هاديس «زوجًا غذائيًا».
goal-tubeworms-title = الريش الأحمر
goal-tubeworms-text = وطّن الديدان الأنبوبية العملاقة.
goal-tubeworms-done = الديدان الأنبوبية بلا فم ولا أمعاء. تترك البكتيريا داخلها تأكل عنها. ملكية جدًا.
goal-five-title = بحر متواضع
goal-five-text = اجعل خمسة أنواع مستوطنة في آن واحد.
goal-five-done = خمسة أنواع. توقف أوليمبوس عن الضحك وبدأ يضيّق عينيه.
goal-krill-title = الكريل وصل
goal-krill-text = وطّن الكريل.
goal-krill-done = وصل الكريل. في مكان ما يشعر حوت بأمل غامض.
goal-both-title = عالمان
goal-both-text = وطّن ثلاثة أنواع عند المنافس وثلاثة في المحيط المفتوح.
goal-both-done = ضوء الشمس والكبريتيد، كلاهما يعمل لك. هيليوس منزعج لأنه نصف الحكاية فقط.
goal-three_vents-title = حلقة النار
goal-three_vents-text = اجعل ثلاثة منافس مفتوحة في آن واحد.
goal-three_vents-done = ثلاثة منافس. هيفيستوس يريد أن يعرف من يستخدم كيره.
goal-faces-title = شيء له وجه
goal-faces-text = وطّن أي نوع من المستوى 3.
goal-faces-done = مفترس! توقف زيوس عن إرسال البرق وبدأ يرسل رسائل.
goal-otters-title = ثعالب البحر، من فضلك
goal-otters-text = وطّن ثعالب البحر على ساحل عشب البحر.
goal-otters-done = تأكل ثعالب البحر القنافذ، فتكف القنافذ عن أكل عشب البحر، فيعود عشب البحر. يسميها علماء البيئة «سلسلة غذائية متتالية». وتسميها ثعالب البحر الغداء.
goal-lanternfish-title = المناوبة الليلية
goal-lanternfish-text = وطّن سمك الفانوس.
goal-lanternfish-done = يصعد سمك الفانوس كل ليلة بالمليارات. وقد ظنه مشغّلو السونار ذات مرة قاع البحر.
goal-ten-title = بحر حقيقي
goal-ten-text = اجعل عشرة أنواع مستوطنة في آن واحد.
goal-ten-done = عشرة أنواع. ديميتر تسأل إن كنت تقبل متدربين.
goal-raise-title = تنسيق الحدائق
goal-raise-text = ارفع القاع في مكان ما. الضحاضح الجديدة بيوت جديدة لعشب البحر والمرجان.
goal-raise-done = في الأساطير اقتلعتَ قطعة من جزيرة كوس لترميها على عملاق، فصارت جزيرة نيسيروس. الضفة الضحلة ألطف مع الجيران. والضفاف الحقيقية، مثل ضفة جورج، بؤر صيد غنية.
goal-triton-title = سميّي
goal-triton-text = وطّن البوق العملاق على الشعاب.
goal-triton-done = أبواق عملاقة! تأكل نجوم البحر تاج الشوك، وأصدافها تصنع بوقًا رائعًا. وأنا أعلم بذلك يا مولاي.
goal-three_gardens-title = خمس حدائق
goal-three_gardens-text = وطّن ثلاثة أنواع في كلٍّ من المنافس والنزّ والمحيط المفتوح وعشب البحر والشعاب.
goal-three_gardens-done = المنافس والنزّ والمياه المفتوحة وعشب البحر والشعاب، كلها لك. بدأت أمفيتريت تسميه «محيطنا».
goal-fifteen-title = يعجّ بالحياة
goal-fifteen-text = اجعل خمسة عشر نوعًا مستوطنة في آن واحد.
goal-fifteen-done = خمسة عشر نوعًا. توقف أوليمبوس رسميًا عن الضحك.
goal-copepods-title = صغيرة لكنها جبّارة
goal-copepods-text = وطّن مجدافيات الأرجل.
goal-copepods-done = قد تكون مجدافيات الأرجل أكثر الحيوانات عددًا على الأرض. يصعد كثير منها مئات الأمتار كل ليلة ليتغذى، ثم يغوص مع الفجر.
goal-abalone-title = حلزون مترف
goal-abalone-text = وطّن أذن البحر الحمراء.
goal-abalone-done = أذن البحر الحمراء هي الأكبر في العالم، إذ تبلغ أصدافها نحو 30 سم. ومع ذلك فهي، علميًا، حلزون بحري.
goal-parrotfish-title = صُنّاع الرمل
goal-parrotfish-text = وطّن سمك الببغاء.
goal-parrotfish-done = يكشط سمك الببغاء الطحالب عن صخور المرجان ويُخرج الصخر المطحون رملًا. السمكة الكبيرة تصنع مئات الكيلوغرامات في السنة. استمتع بالشاطئ.
goal-seep_tubeworms-title = ريش بارد
goal-seep_tubeworms-text = وطّن ديدان النزّ الأنبوبية.
goal-seep_tubeworms-done = تنمو ديدان النزّ الأنبوبية ببطء شديد. يُعتقد أن بعضها يعيش أكثر من 250 عامًا، فهي من أطول الحيوانات المعروفة عمرًا.
goal-open_six-title = صحراء زرقاء تُزهر
goal-open_six-text = اجعل ستة أنواع من المحيط المفتوح مستوطنة.
goal-open_six-done = معظم المحيط المفتوح صحراء زرقاء فقيرة بالمغذيات. ستة أنواع هنا تُعدّ زحامًا.
goal-kelp_four-title = غابة تحت الماء
goal-kelp_four-text = اجعل أربعة أنواع من غابة عشب البحر مستوطنة.
goal-kelp_four-done = يمكن لعشب البحر العملاق أن ينمو نحو نصف متر في اليوم، فهو من أسرع الكائنات نموًا على الأرض.
goal-reef_four-title = شعاب بإطلالة
goal-reef_four-text = اجعل أربعة أنواع من الشعاب المرجانية مستوطنة.
goal-reef_four-done = تغطي الشعاب المرجانية أقل بكثير من واحد بالمئة من قاع البحر، لكنها موطن نحو ربع الأنواع البحرية المعروفة.
goal-seep_garden-title = طين له نبض
goal-seep_garden-text = اجعل أربعة أنواع من النزّ البارد مستوطنة.
goal-seep_garden-done = أربعة أنواع تعيش على غاز يتسرب من الطين. تأكل ميكروبات النزّ كثيرًا من هذا الميثان قبل أن يبلغ الهواء.
goal-bait_ball-title = كرة الطُعم
goal-bait_ball-text = وطّن الأنشوفة.
goal-bait_ball-done = تتجمع الأنشوفة في كرات متراصة حين تُطارد، فتقل فرصة أن تكون كل سمكة هي المأكولة. في الكثرة أمان، غالبًا.
goal-hagfish-title = وقت المخاط
goal-hagfish-text = وطّن الجريث المخاطي.
goal-hagfish-done = يملأ الجريث المخاطي دلوًا بالمخاط في ثوانٍ. وأسماك القرش التي تعضّه تتراجع عادةً وهي تختنق.
goal-osedax-title = وليمة العظام
goal-osedax-text = وطّن الديدان الآكلة للعظام على جيفة الحوت.
goal-osedax-done = ليس لديدان أوسيداكس فم ولا أمعاء. تذيب عظام الحوت بالحمض وتترك البكتيريا في جذورها تتولى الهضم. الإناث وحدها تكبر هكذا، أما الذكور فصغيرة جدًا وتعيش داخلها.
goal-big_game-title = صيد كبير
goal-big_game-text = وطِّن أي نوع من المستوى 5.
goal-big_game-done = انتقل إلى بحرك شيء كبير بما يكفي ليأكل سمكة تونة. سأل زيوس، بلا مبالاة مصطنعة، إن كان يعض.
goal-leviathan-title = لوياثان
goal-leviathan-text = وطِّن أي حيوان من المستوى 6: حوتًا أو دلفينًا أو أوركا أو قرشًا من القمة.
goal-leviathan-done = مفترس القمة في بحرك. صمت زيوس تمامًا. تقول هيرا إن هذا هو صوت الحسد.

## Settings screen

settings-title = الإعدادات
settings-open = الإعدادات
settings-done = تم
settings-reset-tab = إعادة ضبط هذه الصفحة
settings-on = تشغيل
settings-off = إيقاف
settings-tab-general = عام
settings-tab-audio = الصوت
settings-tab-display = العرض
settings-tab-controls = التحكم
settings-general-language = اللغة
settings-general-autosave = الحفظ التلقائي
settings-general-where = تُحفظ الإعدادات في:
settings-audio-master = مستوى الصوت العام
settings-audio-ambience = صوت البحر المحيط
settings-audio-effects = المؤثرات الصوتية
settings-audio-mute = كتم كل الأصوات
settings-audio-life = أصوات الكائنات البحرية
settings-audio-background = كتم الصوت في الخلفية
settings-audio-note = صوت البحر المحيط هو همهمة الماء والنداءات البعيدة. أصوات الكائنات البحرية هي أصوات الأنواع التي استقرت في بحرك.
settings-tab-graphics = الرسومات
settings-graphics-preset = الجودة
settings-graphics-low = منخفضة
settings-graphics-medium = متوسطة
settings-graphics-high = عالية
settings-graphics-custom = مخصصة
settings-graphics-scale = دقة العرض
settings-graphics-aa = تنعيم الحواف
settings-graphics-bloom = التوهج
settings-graphics-particles = الثلج البحري وأشعة الضوء
settings-graphics-distance = مسافة ظهور الكائنات
settings-graphics-crowds = عدد الكائنات في كل منطقة
settings-graphics-haze = الضباب البعيد
settings-graphics-frame-cap = حد معدل الإطارات
settings-graphics-unlimited = بلا حد
settings-graphics-fps = { $fps } إطار/ث
settings-graphics-background = توفير الطاقة في الخلفية
settings-graphics-note = الإعدادات المنخفضة تساعد الحواسيب الأبطأ. تحت 100٪ يُرسم البحر بعدد أقل من البكسلات ثم يُمدّ، ويبقى النص واضحًا.
settings-display-mode = وضع النافذة
settings-display-windowed = نافذة
settings-display-borderless = ملء الشاشة بلا حدود
settings-display-fullscreen = ملء الشاشة
settings-display-resolution = حجم النافذة
settings-display-resolution-note = يُطبَّق حجم النافذة في وضع النافذة فقط.
settings-display-vsync = المزامنة الرأسية
settings-display-ui-scale = حجم الواجهة
settings-camera-rotate = سرعة دوران الكاميرا
settings-camera-zoom = سرعة تكبير الكاميرا
settings-camera-pan = سرعة تحريك الكاميرا
settings-camera-invert = عكس السحب الرأسي
settings-controls-press = اضغط مفتاحًا...
settings-controls-help =
    انقر على مفتاح ثم اضغط المفتاح الجديد (Esc للإلغاء). إذا كان المفتاح مستخدمًا يتبادلان مكانيهما.
    ثابت: السحب بالزر الأيمن للتدوير، العجلة للتكبير، السحب بالزر الأوسط للتحريك، Shift مع النقر لمواصلة التصويب، Esc للإلغاء أو فتح القائمة.
action-pan-forward = تحريك للأمام
action-pan-back = تحريك للخلف
action-pan-left = تحريك لليسار
action-pan-right = تحريك لليمين
action-rise = رفع الكاميرا
action-sink = خفض الكاميرا
action-turn-left = التفاف لليسار
action-turn-right = التفاف لليمين
action-center = التمركز على المنطقة
action-power-1 = هزّ الأرض
action-power-2 = تحريك التيارات
action-power-3 = تخصيب المياه
action-power-4 = رفع قاع البحر
action-pause = إيقاف مؤقت
action-speed-1 = السرعة ⁦1x⁩
action-speed-3 = السرعة ⁦3x⁩
action-speed-10 = السرعة ⁦10x⁩
action-speed-30 = السرعة ⁦30x⁩
action-overlay = تبديل الطبقة
action-shallower = عرض أقل عمقًا
action-deeper = عرض أعمق
action-quicksave = حفظ سريع
action-quickload = تحميل سريع
action-mute = كتم الصوت
action-hide-hud = إخفاء الواجهة
hud-hidden-hint = أُخفيت الواجهة. انقر أو اضغط أي مفتاح لإعادتها.
key-space = Space

## New interface (Sea Keeper UI)

menu-kicker = بوسيدون
menu-choose = اختر أين تبدأ الحياة
menu-suggested = ابدأ هنا
branch-blurb-vents = دخان أسود حار على حيد وسط المحيط. البكتيريا تأكل الكبريتيد، والديدان الأنبوبية تزرع البكتيريا.
branch-blurb-open = مياه زرقاء مشمسة وعوالق تنجرف. حرّك المياه العميقة وأطعم الازدهار.
branch-blurb-kelp = ساحل صخري بارد وغابة تحت الماء. أبقِ قنافذ البحر تحت السيطرة.
branch-blurb-seeps = غاز طبيعي يتسرب من طين منحدر. بطيء وثابت ورائحته كريهة جدًا.
branch-blurb-reef = دافئ وصافٍ ومزدحم. المرجان يبني المدينة، وموجات الحر تهدمها.
branch-energy = مصدر الطاقة: { $energy }
branch-energy-vents = كبريتيد المنافس
branch-energy-open = ضوء الشمس
branch-energy-kelp = ضوء الشمس والتيارات الصاعدة
branch-energy-seeps = ميثان من الطين
branch-energy-reef = ضوء الشمس والمياه الدافئة
difficulty-gentle = بداية سهلة
difficulty-steady = متوسط
difficulty-hard = صعب
top-glory = المجد { $glory }
top-glory-income = +{ $income } كل فصل
top-season = { $season }، السنة { $year }
top-settled = الأنواع المستوطنة: { $count }
top-settled-sub = { $arriving } تستوطن الآن، { $could } قد تأتي
btn-layers = الطبقات
btn-cutaway = مقطع
btn-cutaway-to = اقطع حتى { $band }
power-cost = { $cost } مجد
power-needs = يلزم { $cost } مجد
power-recharging = يعود بعد فصول: { $seasons }
aim-title = { $power }
aim-click = انقر لاستخدامه هنا (-{ $cost } مجد)
aim-cancel = Esc للإلغاء. اضغط Shift مع الاستمرار لمواصلة التصويب.
aim-look-earth-shake = ابحث عن: الحيد في المنتصف، أو تلّ باهت على المنحدر الغربي.
aim-look-stir-currents = ابحث عن: مياه عميقة بجوار مياه ضحلة مشمسة.
aim-look-seed-waters = ابحث عن: مياه مشمسة ينقصها الحديد أو السيليكا (تظهرها الطبقات).
aim-look-raise-seabed = ابحث عن: مياه عميقة تريد تحويلها إلى مياه ضحلة.
cant-do-title = لا يمكن ذلك يا مولاي
hover-zone = المنطقة { $x }، { $y }
hover-zone-sub = العمق { $depth } م، عدد الأنواع هنا: { $count }
hover-click = انقر لعرض هذه المنطقة
legend-where = تُعرض طبقة { $band }
legend-low = منخفض
legend-high = مرتفع
legend-dark = مظلم
legend-full-sun = شمس كاملة
legend-light-note = مقياس لوغاريتمي. تحتاج الطحالب إلى نحو 1% من ضوء سطح البحر.
layer-off = بلا طبقة
layer-nitrate = النترات (N)
layer-iron = الحديد (Fe)
layer-silica = السيليكا (Si)
layer-sulfide = الكبريتيد (H2S)
layer-temperature = درجة الحرارة
layer-light = ضوء الشمس
layer-species = أين يعيش النوع المختار
challenge-next = التحدي التالي
challenge-progress = { $have } من { $need }
challenge-reward = +{ $reward } مجد
challenge-more = تحديات أخرى تنتظر: { $count }
tier-chip = م{ $tier }
type-producer = منتج ضوئي
type-chemo = تخليق كيميائي
type-symbiont = مضيف تكافلي
type-grazer = راعٍ
type-scavenger = قمّام
type-predator = مفترس
food-detritus = فتات عضوي (الثلج البحري)
food-sulfide = الكبريتيد
sp-scouting = استكشاف: { $count } من { $needed } فصول جيدة متتالية
sp-settling = استيطان: { $count } من { $needed } فصول فوق { $mvp }
sp-cooldown = رحل الآن. قد يحاول مجددًا بعد فصول: { $seasons }.
sp-locked = يجب أن يستوطن طعامه أولًا.
sp-locked-tier = لا تأتي الحيوانات الكبيرة إلا إلى بحر استوطن فيه نوع من المستوى { $tier } بالفعل.
sp-biomass = الكتلة الحيوية { $biomass } (يلزم { $mvp } للبقاء)
sp-food = الطعام:
sp-food-plenty = وفير ({ $percent }٪)
sp-food-some = بعضه ({ $percent }٪)
sp-food-scarce = شحيح ({ $percent }٪)
sp-eats = يأكل
sp-energy = { $energy } مع المغذيات
sp-eaten-by = يأكله
sp-history = التعداد في الفصول الأخيرة
sp-fact = حقيقة فعلًا
sp-show-map = أرني أين يعيش
codex-title = الموسوعة
codex-sub = كل أنواع هذا البحر حسب المستوى. اختر نوعًا لترى ماذا يأكل ومن يأكله.
codex-close = إغلاق
codex-count = { $settled }/{ $total }
codex-eats = طعام النوع المختار
codex-eaten-by = يأكل النوع المختار
codex-pick = اختر نوعًا لترى تفاصيله.
codex-details = التفاصيل في اللوحة الجانبية
drawer-zone = المنطقة
drawer-species = النوع
drawer-pick-zone = انقر منطقة في البحر لترى ماءها وحياتها.
drawer-pick-species = اختر نوعًا من منطقة أو من السجل أو من الموسوعة.
zone-title = المنطقة { $x }، { $y }
zone-depth = العمق { $depth } م
zone-chip-vent = منفس نشط
zone-chip-seep = منفذ تسرب
zone-chip-seep-dormant = منفذ تسرب خامد
zone-life-count = الأنواع: { $count }
zone-temp = { $temp }°م
zone-light = ضوء { $percent }%
zone-light-dark = لا ضوء
zone-water = الماء
zone-life = الحياة
zone-biomass = كتلة حيوية
chem-nitrate = النترات
chem-iron = الحديد
chem-silica = السيليكا
chem-sulfide = الكبريتيد
chem-methane = الميثان
level-trace = أثر
level-low = قليل
level-medium = متوسط
level-rich = غني
level-plenty = وفير
log-title = سجل تريتون
log-empty = لا شيء هنا بعد.
log-note = تريتون
log-filter-all = الكل
log-filter-life = الحياة
log-filter-earth = الأرض
log-filter-seasons = الفصول
log-filter-olympus = أوليمبوس
log-filter-trouble = مشكلات
log-when = { $season }، السنة { $year }
log-show-me = أرني
log-about = النوع
log-season = بداية { $season }
log-arrived = رُصد { $species }
log-established = استوطن { $species }
log-failed = رحل { $species }
log-collapsed = انهيار { $species }
log-recolonizing = اختفى { $species }
log-vent-opened = منفس جديد
log-seep-woken = استيقظ منفذ تسرب
log-vent-sealed = أُغلق منفس
log-vent-waning = منفس يضعف
log-vent-died = برد منفس
log-storm = عاصفة
log-heatwave = موجة حر
log-goal = أُنجز التحدي: { $title } (+{ $reward })
log-stir = تحركت التيارات
log-seed = بُذرت المياه
log-raise = ارتفع قاع البحر
guide-step = نصائح تريتون، { $n } من { $total }
guide-next = التالي
guide-finish = تم
guide-skip = تخطَّ النصائح
guide-welcome-title = أهلًا بك يا بوسيدون
guide-welcome-vents = يبدأ بحرك عند منفس دافئ على الحيد، حيث تعيش البكتيريا على الكبريتيد. كل ما عدا ذلك يجب أن تجذبه، ولا يمكنك أن تأمر سمكة واحدة. أنت تشكّل الماء، والحياة تقرر.
guide-welcome-open = يبدأ بحرك في مياه مفتوحة مشمسة فيها قليل من الدياتومات. كل ما عدا ذلك يجب أن تجذبه، ولا يمكنك أن تأمر سمكة واحدة. أنت تشكّل الماء، والحياة تقرر.
guide-welcome-kelp = يبدأ بحرك على ساحل صخري بارد ثبتت فيه عشب البحر. كل ما عدا ذلك يجب أن تجذبه، ولا يمكنك أن تأمر سمكة واحدة. أنت تشكّل الماء، والحياة تقرر.
guide-welcome-seeps = يبدأ بحرك على منحدر يتسرب فيه الغاز من الطين وتأكله الميكروبات. كل ما عدا ذلك يجب أن تجذبه، ولا يمكنك أن تأمر سمكة واحدة. أنت تشكّل الماء، والحياة تقرر.
guide-welcome-reef = يبدأ بحرك في مياه الجنوب الدافئة حيث استقر المرجان. كل ما عدا ذلك يجب أن تجذبه، ولا يمكنك أن تأمر سمكة واحدة. أنت تشكّل الماء، والحياة تقرر.
guide-power-title = استخدم قوة
guide-power = اختر قوة من الشريط في الأسفل (أو اضغط رقمها)، ثم انقر البحر. التلميح بجوار المؤشر يخبرك بما ستفعله هناك وبكم ستكلف.
guide-speed-title = دع الوقت يجري
guide-speed = تتحرك الحياة بالفصول. سرّع الوقت إلى 3x أو أكثر بالأزرار في أعلى اليمين.
guide-scout-title = انظر من قد يأتي
guide-scout = افتح الموسوعة، أو انقر نوعًا في اللوحة الجانبية، لترى أي طعام يحتاجه قبل أن ينتقل إلى هنا.
guide-done-title = البحر لك
guide-done = تابع التحدي التالي في أعلى اليسار. سجل تريتون يخبرك بما حدث، وزر أرني يأخذك إلى هناك.
## قوى جديدة: الأسماء والشرح والأخطاء والأخبار

power-halcyon-days = أيام الهلكيون
power-spring-tide = المد الأعظم
power-serpentine-vent = منفس سربنتيني
power-shrug-shelf = هزّ الرصيف القاري
power-aeolus-winds = رياح أيولوس
power-tritons-conch = صدفة تريتون
power-proteus = اسأل بروتيوس
power-help-halcyon-days = أيام الهلكيون (في الشتاء فقط): لا عواصف في رقعة 7x7 لفصل كامل. في الأسطورة هدّأ أيولوس الرياح 14 يومًا حول الانقلاب الشتوي لتبني ابنته ألكيوني، وقد صارت طائر رفراف، عشها على البحر. استخدمها لحماية عشب البحر والوافدين الضعفاء.
power-help-spring-tide = المد الأعظم (في المحاق أو البدر فقط): خلط مدّي قوي على الرصيف الضحل في رقعة 7x7 لأسبوعين، وقليل منه في المياه العميقة. في المحاق والبدر تصطف الشمس والقمر، ويضاف مدّ الشمس، وهو نحو نصف مدّ القمر. راقب القمر في الشريط العلوي.
power-help-serpentine-vent = منفس سربنتيني: افتح منفسًا باردًا قلويًا بلا صهارة، حيث يتفاعل ماء البحر مع صخور الوشاح. يعطي نحو ثلث ناتج المدخنة السوداء، لكنه لا يموت أبدًا. حقل المدينة المفقودة الحقيقي ينفث منذ أكثر من 120 ألف عام، وأكبر مداخنه اسمها بوسيدون.
power-help-shrug-shelf = هزّ الرصيف القاري: صوّب على حافة الرصيف لترسل انهيارًا طينيًا تحت الماء إلى أسفل المنحدر. معظم الفتات هناك ونصف أحياء القاع ينصبّ في الجار الأعمق طعامًا للقمّامات. عام 1929 جرى انهيار قرب نيوفاوندلاند بسرعة 60 إلى 100 كم/ساعة وقطع 12 كابلًا عبر الأطلسي.
power-help-aeolus-winds = رياح أيولوس: انقر على نصف الخريطة الذي تريد فيه صعود المياه العميقة. طوال عام تدفع الريح مياه السطح هناك بعيدًا عن الساحل، فتصعد مياه عميقة غنية مكانها، كما قبالة كاليفورنيا وبيرو. النصف الآخر ينال أقل.
power-help-tritons-conch = صدفة تريتون: يعزف تريتون صوت شعاب صحية فوق رقعة 5x5 لفصلين. هناك يحسب المؤسسون الفصول الجيدة بضعف السرعة. تشغيل تسجيلات شعاب صحية فوق شعاب متضررة ضاعف فعلًا عدد الأسماك التي وصلت.
power-help-proteus = اسأل بروتيوس: عجوز البحر الذي يرعى فقمات بوسيدون مُلزم بقول الحق إن تمسكت به وهو يغيّر أشكاله. يتنبأ بعواصف الفصل القادم وموجات حره، والمنافس التي ستموت قريبًا، والمؤسسين الذين يفصلهم عن الوصول فصل جيد واحد.
err-locked = هذه القوة لم تُفتح بعد
err-wrong-season = هذا لا يعمل إلا في { $season }
err-needs-spring-tide = هذا لا يعمل إلا في المحاق أو البدر
err-no-slope = لا توجد مياه أعمق بجوارك لينزلق إليها الطين
err-vent-here = يوجد منفس هنا بالفعل
moon-new = محاق (مد أعظم)
moon-waxing = قمر متزايد
moon-full = بدر (مد أعظم)
moon-waning = قمر متناقص
feed-halcyon = تهدأ الريح. في مكان ما يبني طائر رفراف عشه في عرض البحر، وليس هكذا تفعل طيور الرفراف، لكنها أسطورة.
feed-spring-tide = تشد الشمس والقمر معًا. يغمر المد الرصيف ويقلّبه من أعلاه إلى أسفله.
feed-shrug = تنهار حافة الرصيف. نهر من الطين يهدر نازلًا المنحدر، والقمّامات في الأسفل تُعدّ المائدة.
feed-aeolus = يفتح أيولوس قربة الرياح. ساحل سيصعد ماؤه العميق طوال العام، والآخر سيعبس.
feed-conch = ينفخ تريتون في الصدفة. يبدو الصوت كفرقعة الروبيان المسدس وتذمّر الأسماك، وهذا عند اليرقة يعني البيت.
unlock-line-raise = صار قاع البحر نفسه لك ترفعه.
unlock-line-halcyon = أُعجب أيولوس بأنك استخدمت ثلاث قوى دون أن تكسر شيئًا. يعيرك بحارًا شتوية هادئة.
unlock-line-spring-tide = لاحظت سيليني كم تقلّب البحر. ستصفّ لك القمر.
unlock-line-serpentine = تعلمت الطريقة البطيئة لصنع منفس: صبّ ماء البحر على صخور الوشاح وانتظر.
unlock-line-shrug = شيء في الأعماق يريد طينًا. يمكنك أن تلبّي.
unlock-line-aeolus = مفترس له وجه! يريد أيولوس أن يرى ما يحدث مع ريح أقوى. سيعيرك الرياح السائدة، عامًا في كل مرة.
unlock-line-conch = أخرج تريتون محارته القديمة. والآن وقد سكنت الحيوانات هنا، يمكنه أن يستدعي المزيد منها بصوت شعاب مزدحمة.
unlock-line-proteus = قرر بروتيوس أن بحرك يستحق المراقبة. تمسّك به جيدًا وسيخبرك بالمستقبل.
feed-prophecy = بروتيوس، بعد أن صار أسدًا ثم أفعى ثم فهدًا: "{ $lines }"
prophecy-no-storms = لا عواصف في الفصل القادم.
prophecy-storms = عدد العواصف في الفصل القادم: { $count }.
prophecy-heatwave = موجة حر قادمة.
prophecy-vents = عدد المنافس التي ستموت خلال فصلين: { $count }.
prophecy-arrivals = على وشك الوصول: { $species }.
action-power-5 = أيام الهلكيون
action-power-6 = المد الأعظم
action-power-7 = منفس سربنتيني
action-power-8 = هزّ الرصيف القاري
action-power-9 = رياح أيولوس
action-power-10 = صدفة تريتون
action-power-11 = اسأل بروتيوس
aim-look-halcyon-days = ابحث عن: عشب بحر أو وافدين جدد ستحطمهم عاصفة شتوية.
aim-look-spring-tide = ابحث عن: مياه رصيف ضحلة، في المحاق أو البدر.
aim-look-serpentine-vent = ابحث عن: أي قاع عميق بلا منفس. إنه ضعيف، فضعه قرب ما يحتاجه.
aim-look-shrug-shelf = ابحث عن: الحافة حيث يهبط الرصيف الضحل إلى المياه العميقة.
aim-look-aeolus-winds = ابحث عن: نصف الخريطة الذي تريده غنيًا طوال العام.
aim-look-tritons-conch = ابحث عن: الرقعة التي تريد أن يصل إليها المؤسسون.
aim-look-proteus = ابحث عن: أي مكان. إنه يرى البحر كله.
log-halcyon = أيام الهلكيون
log-spring-tide = المد الأعظم
log-shrug = انزلق الرصيف
log-aeolus = تهب رياح أيولوس
log-conch = صدفة تريتون
log-power-unlocked = قوة جديدة: { $name }
log-prophecy = بروتيوس يتكلم

# Endgames and whale fall
start-whalefall = سقوط الحوت
tab-whalefall = سقوط الحوت
branch-whalefall = سقوط الحوت
branch-blurb-whalefall = حوت ميت على السهل السحيق. تنظّفه الكائنات القمّامة، وتأكل الديدان عظامه، ويتحوّل دهنه إلى فتحة حرارية صغيرة.
branch-energy-whalefall = جثة حوت، ثم كبريتيدها
branch-locked-whalefall = وطّن حوتًا في أي لعبة لفتح هذه البداية.
opening-whalefall = تريتون: مولاي، البحر فارغ وأوليمبوس يضحك. غرق أحد حيتانك إلى السهل السحيق، وأسماك الجريث المخاطي في الطريق بالفعل. سيُطعم الأعماق عقودًا إن أسرعت.
guide-welcome-whalefall = يبدأ بحرك من جثة حوت على قاع البحر العميق. تُطعم أولًا الكائنات القمّامة، ثم آكلات العظام، ثم حُصر الميكروبات المحبة للكبريتيد، وفي يوم ما لا يبقى منها إلا العظام. قبل ذلك، هزّ الحيد وأيقظ النزّ.
log-whalefall = سقوط حوت
feed-whalefall = استقرت جثة حوت على قاع البحر. أولًا القمّامات، ثم ديدان العظام، ثم عقود من الكبريتيد.
log-whalefall-unlocked = بداية جديدة: سقوط الحوت
feed-whalefall-unlocked = استوطن أول حوت لك. من لعبتك القادمة يمكنك أن تبدأ من حوت غارق.
log-endgame = أوليمبوس يعترف: { $title } (+{ $reward })
endgame-won = تحقّق
triumph-kicker = أوليمبوس يعترف
triumph-reward = +{ $reward } مجد
triumph-laurels = تحقّق { $count } من { $total } نهايات في هذا البحر. كل واحدة إكليل غار يضيف مجدًا ابتدائيًا إلى كل لعبة قادمة.
triumph-continue = واصل الحكم
menu-laurels = أكاليل الغار: { $count } (+{ $glory } مجد ابتدائي)
log-laurels = أكاليلك: { $count }، تساوي +{ $glory } مجد ابتدائي.

species-whalefall_bacteria = بكتيريا العظام
species-whalefall_bacteria-fact = قد يكون ما يصل إلى 60% من وزن هيكل الحوت دهنًا. تفكّك البكتيريا هذا الدهن وتطلق الكبريتيد، فتتحوّل العظام إلى فتحة حرارية صغيرة تعمل عقودًا.
species-osedax = دودة آكلة العظام
species-osedax-fact = ليس لديدان أوسيداكس فم ولا أمعاء. تحفر في عظام الحيتان بجذور تفرز الحمض، وتحمل الإناث في داخلها عشرات الذكور القزمة المجهرية.
species-whalefall_amphipod = مزدوجات الأرجل القمّامة
species-whalefall_amphipod-fact = تعثر القمّامات على جثة الحوت الطازجة خلال ساعات، وتنزع معًا عشرات الكيلوغرامات من اللحم يوميًا. وتصل مزدوجات الأرجل في أسراب بالآلاف.
species-whalefall_mussel = بلح بحر سقوط الحوت
species-whalefall_mussel-fact = بلح البحر الصغير من جنس إيداس على عظام الحيتان قريب جدًا من بلح بحر الفتحات الحرارية والنزّ البارد. ربما كانت جثث الحيتان هي الحجارة التي عبر عليها لينتشر في أعماق البحر.
species-king_crab = سلطعون ملكي عميق
species-king_crab-fact = تطوّرت السلطعونات الملكية من السلطعونات الناسكة. حوّل التطور كائنًا ما إلى سلطعون خمس مرات منفصلة على الأقل، ويسمي علماء الأحياء ذلك التسلطع.
species-sleeper_shark = قرش نائم
species-sleeper_shark-fact = قرش غرينلاند، وهو من أسماك القرش النائمة، يسبح بأقل من 3 كم في الساعة وقد يعيش نحو 400 عام. قدّر العلماء عمره بالكربون المشع في عدسات عينيه.
endgame-abyssal_hunter-title = صياد الأعماق
endgame-abyssal_hunter-text = وطّن حيتان العنبر وحيتان كوفييه المنقارية، أعمق الغواصين على الأرض.
endgame-abyssal_hunter-done = أوليمبوس يعترف لك بالأعماق. سُجّل حوت كوفييه منقاري يغوص 2,992 مترًا، وبقي آخر تحت الماء 3 ساعات و42 دقيقة. أما زيوس فلا يستطيع حبس أنفاسه طوال خطبة من خطبه.
endgame-ocean_giant-title = عملاق المحيط
endgame-ocean_giant-text = وطّن حوتًا كبيرًا (أزرق أو أحدب) ودلافين شائعة في المحيط المفتوح.
endgame-ocean_giant-done = أوليمبوس يعترف لك بالمحيط المفتوح. الحوت الأزرق أكبر حيوان معروف عاش على الإطلاق، أكبر من أي ديناصور، ومع ذلك يأكل حيوانات بحجم مشبك الورق. توقف زيوس عن تسمية نفسه بالكبير.
endgame-coastal_ruler-title = سيد الساحل
endgame-coastal_ruler-text = وطّن أسماك القرش الأبيض الكبير والدلافين قارورية الأنف على الساحل.
endgame-coastal_ruler-done = أوليمبوس يعترف لك بالساحل. لكل دلفين قاروري الأنف صفير مميز يعمل مثل الاسم، ويجيب حين يقلّده دلفين آخر. يشكّ زيوس في أن لديهم اسمًا له أيضًا.
endgame-orca_capstone-title = ذئاب البحر
endgame-orca_capstone-text = وطّن الحيتان القاتلة بينما يكون في كل طريق (الأعماق والمحيط المفتوح والساحل) مفترس أعلى آخر مستوطن.
endgame-orca_capstone-done = أوليمبوس يستسلم. قبالة جنوب أفريقيا، يصطاد حوتان قاتلان اسمهما بورت وستاربورد أسماك القرش الأبيض من أجل أكبادها، وقد هربت أسماك القرش من المنطقة. وهرب زيوس من المنطقة أيضًا.

## Worlds and saves
menu-new-game = لعبة جديدة
menu-new-game-sub = سمِّ بحرًا جديدًا واختر أين تبدأ الحياة
menu-worlds = العوالم والحفظ
menu-worlds-sub = { $count ->
    [one] عالم واحد
    [two] عالمان
    [few] { $count } عوالم
    [many] { $count } عالمًا
   *[other] { $count } عالم
}
menu-back = رجوع
world-name = اسم العالم
world-name-placeholder = انقر لتسميته، أو اترك ذلك للبحر
world-name-default = { $start } { $n }
worlds-empty = لا عوالم بعد. ابدأ واحدًا وسيُحفظ هنا.
worlds-missing = هذا العالم لم يعد موجودًا. ربما حُذف خارج اللعبة.
world-card-line = لُعب { $ago } · الحفظ: { $count }
world-detail-line = { $start } · خريطة { $size } · بدأ { $ago }
world-rename = إعادة التسمية
world-rename-done = احفظ الاسم
world-rename-cancel = إلغاء
world-play = العب من أحدث حفظ
world-delete = احذف العالم
world-delete-confirm = انقر مرة أخرى لحذفه نهائيًا
world-saves = الحفظ
world-no-saves = لا يوجد حفظ في هذا العالم.
save-kind-auto = حفظ تلقائي
save-kind-quick = حفظ سريع
save-kind-manual = محفوظ
save-row-line = حُفظ { $ago } · مجد { $glory }
save-load = تحميل
save-delete-confirm = حذف؟
delete-failed = تعذّر الحذف: { $error }
save-no-world = هذا البحر غير محفوظ على القرص، لذا لا يمكن حفظه.
autosave-failed-title = فشل الحفظ التلقائي
time-just-now = الآن
time-minutes-ago = منذ { $n } دقيقة
time-hours-ago = منذ { $n } ساعة
time-days-ago = منذ { $n } يوم
settings-autosave-every = كل { $minutes } دقيقة
game-menu-unsaved = بحر غير محفوظ
game-menu-resume = متابعة
game-menu-save = احفظ اللعبة
game-menu-quit = احفظ وعُد إلى الشاشة الرئيسية
game-menu-quit-unsaved = عُد إلى الشاشة الرئيسية
game-menu-quit-anyway = اخرج دون حفظ
game-menu-load = حمّل حفظًا
## اللحظات الحاسمة: تتوقف اللعبة وتطير الكاميرا إلى المرات الأولى الكبيرة.
settings-tab-moments = اللحظات الحاسمة
settings-moments-intro = عندما يحدث شيء كبير لأول مرة، تتوقف اللعبة مؤقتًا وتطير الكاميرا إلى هناك حتى لا يفوتك.
settings-moments-enabled = الإيقاف المؤقت عند اللحظات الحاسمة
settings-moments-zoom = نقل الكاميرا إلى هناك
settings-moments-new-tier = أول وصول إلى مستوى جديد
settings-moments-tier-settled = أول نوع من مستوى يستقر
settings-moments-first-whale = حوتك الأول
settings-moments-apex = وصول حيوان تحتاجه نهاية اللعبة
settings-moments-whale-fall = أول سقوط حوت لديك
settings-moments-challenge = إنجاز تحدٍّ
settings-moments-power = قوة جديدة جاهزة
settings-moments-every-species = كل نوع جديد (كثير التكرار)
moment-badge = لحظة حاسمة · متوقفة
moment-tier = المستوى { $tier }
moment-new-tier = يصل مستوى جديد
moment-tier-settled = المستوى { $tier } يثبت أقدامه
moment-first-whale = حوتك الأول!
moment-apex = بطل لأوليمبوس
moment-whale-fall = أول سقوط حوت لديك
moment-challenge = أوليمبوس يلاحظ
moment-power = تستيقظ قوة جديدة
moment-species = نوع جديد
moment-carry-on = متابعة
moment-settings = إعدادات اللحظات الحاسمة

# Achievements
ach-unlocked = إنجاز جديد
ach-open = الإنجازات
ach-title = الإنجازات
ach-count = { $have } من { $total } في كل عوالمك
ach-hidden = واصل اللعب لتكتشف.
ach-first_settler-title = شيء ما بقي
ach-first_settler-text = وطّن أول نوع لك.
ach-first_challenge-title = الأولمب يلاحظ
ach-first_challenge-text = أنجز أحد تحديات الأولمب.
ach-first_power-title = رمح ثلاثي مبلل
ach-first_power-text = استخدم قوة.
ach-all_powers-title = ترسانة كاملة
ach-all_powers-text = افتح كل القوى في لعبة واحدة.
ach-tier_2-title = الرعاة
ach-tier_2-text = وطّن حيوانًا من المستوى 2.
ach-tier_3-title = الصيادون
ach-tier_3-text = وطّن مفترسًا من المستوى 3.
ach-tier_4-title = سمكة كبيرة
ach-tier_4-text = وطّن حيوانًا من المستوى 4.
ach-tier_5-title = العمالقة يتحركون
ach-tier_5-text = وطّن حيوانًا من المستوى 5.
ach-tier_6-title = قمة السلسلة
ach-tier_6-text = وطّن حيوانًا من المستوى 6.
ach-vents_tier_3-title = نار في الأعماق
ach-vents_tier_3-text = بلغ المستوى 3 في لعبة بدأت عند المنافس الحرارية.
ach-seeps_tier_3-title = عزاء بارد
ach-seeps_tier_3-text = بلغ المستوى 3 في لعبة بدأت عند النزّ البارد.
ach-ocean_tier_3-title = الأزرق البعيد
ach-ocean_tier_3-text = بلغ المستوى 3 في لعبة بدأت في المحيط المفتوح.
ach-kelp_tier_3-title = حارس الغابة
ach-kelp_tier_3-text = بلغ المستوى 3 في لعبة بدأت في غابة عشب البحر.
ach-reef_tier_3-title = باني الشعاب
ach-reef_tier_3-text = بلغ المستوى 3 في لعبة بدأت عند الشعاب المرجانية.
ach-whalefall_osedax-title = آكلو العظام
ach-whalefall_osedax-text = وطّن ديدان أوسيداكس في لعبة بدأت عند سقوط حوت.
ach-species_25-title = مذكرات ميدانية
ach-species_25-text = وطّن 25 نوعًا مختلفًا عبر كل ألعابك.
ach-species_all-title = موسوعة كاملة
ach-species_all-text = وطّن كل نوع مرة واحدة على الأقل.
ach-settled_15-title = مياه مزدحمة
ach-settled_15-text = احصل على 15 نوعًا مستوطنًا في وقت واحد.
ach-settled_30-title = يعجّ بالحياة
ach-settled_30-text = احصل على 30 نوعًا مستوطنًا في وقت واحد.
ach-year_10-title = عقد في البحر
ach-year_10-text = بلغ السنة 10 في عالم واحد.
ach-year_50-title = نصف قرن
ach-year_50-text = بلغ السنة 50 في عالم واحد.
ach-endgame_abyssal_hunter-title = سيد الأعماق
ach-endgame_abyssal_hunter-text = افز بنهاية صياد الأعماق.
ach-endgame_ocean_giant-title = سيد البحر المفتوح
ach-endgame_ocean_giant-text = افز بنهاية عملاق المحيط.
ach-endgame_coastal_ruler-title = سيد الشاطئ
ach-endgame_coastal_ruler-text = افز بنهاية سيد الساحل.
ach-endgame_orca_capstone-title = بحر الأوركا
ach-endgame_orca_capstone-text = افز بنهاية ذئاب البحر.
ach-all_laurels-title = متوّج بالغار
ach-all_laurels-text = افز بالنهايات الأربع كلها.
ach-sea_bunny-title = قفزة صغيرة
ach-sea_bunny-text = وطّن أرنب البحر الصغير.
ach-whale_fall_seen-title = هدية من الأعلى
ach-whale_fall_seen-text = شاهد جثة حوت تصل إلى قاع البحر.
ach-seep_woken-title = أيقظ النزّ
ach-seep_woken-text = أيقظ نزًّا باردًا بزلزلة الأرض.
ach-vents_5-title = حلقة النار
ach-vents_5-text = اجعل خمسة منافس مفتوحة في وقت واحد.
ach-comeback-title = فرصة ثانية
ach-comeback-text = اجعل نوعًا اختفى يعود ويستوطن من جديد.
ach-prophecy-title = أمسكه بقوة
ach-prophecy-text = استمع إلى نبوءة من بروتيوس.
ach-all_challenges-title = نفدت أفكار الأولمب
ach-all_challenges-text = أنجز كل تحديات بدايتك في لعبة واحدة.

# Visiting gods and pranks
god-poseidon = بوسيدون
god-zeus = زيوس
god-hades = هاديس
god-helios = هيليوس
god-selene = سيليني
god-demeter = ديميتر
god-hephaestus = هيفايستوس
log-god-visits = { $god } يمرّ بزيارة
feed-visit-zeus = جاء زيوس راكبًا عاصفته ليشاهدك تفشل. وأحضر معه وجبات خفيفة.
feed-visit-hades = صعد هاديس من الطابق السفلي ليشتكي من الضجيج. وليتفقّد بريده أيضًا.
feed-visit-helios = أوقف هيليوس عربته فوق أدفأ مياه ويتأمّل انعكاس وجهه بإعجاب.
feed-visit-selene = خرجت سيليني مع البدر وقرّرت أن البحر كله يقدّم عرضًا من أجلها.
feed-visit-demeter = جاءت ديميتر لتفتّش حديقتك. وأحضرت قمحها الخاص للمقارنة.
feed-visit-hephaestus = شعر هيفايستوس بقاع البحر يتشقّق، فجاء ليرى من يعبث بمصهره.
log-god-left = عاد { $god } إلى بيته
feed-god-left = ملّ { $god } ورحل. لم يمازحه أحد هذه المرة.
log-prank-ready = { $species } يدبّر شيئًا
feed-prank-ready = { $species } يدبّر مقلبًا خلف ظهر { $god }. انقر عليه لتعطيه الإذن.
prank-scheming = يدبّر...
prank-okay = أعطِ الإذن
prank-psst = بسّ. هيا.
log-prank = { $species } دبّر مقلبًا لـ{ $god } (+{ $glory })
feed-prank-again = فعلها { $species } مرة أخرى. و{ $god } لا يجد الأمر مضحكًا.
prophecy-visitors = قادمون للزيارة: { $gods }.
codex-pranks-tab = كتاب المقالب
codex-pranks-vs = ضد
codex-pranks-sub = كل مقلب دبّرته مخلوقاتك لأوليمبوس، في أي لعبة.
codex-pranks-locked = لم يحدث بعد. يجب أن يعيش { $species } قرب { $god } أثناء زيارة.
god-when-zeus = ينزل مع العواصف.
god-when-hades = يصعد عند سقوط حوت أو موت فوهة.
god-when-helios = يأتي في الصيف وموجات الحر.
god-when-selene = تأتي أحيانًا مع البدر.
god-when-demeter = تأتي في الشتاء لتحكم على حديقتك.
god-when-hephaestus = يأتي حين يتشقّق قاع البحر.
prank-otter_bolt-line = سندان جميل يا زيوس.
prank-otter_bolt = كسر ثعلب البحر قنفذ بحر على صاعقة زيوس، ثم دسّ الصاعقة تحت إبطه لوقت لاحق. ثعالب البحر الحقيقية تستخدم الحجارة أدوات، وتحتفظ بحجرها المفضل في جيب جلدي رخو تحت الذراع.
prank-cucumber_guts-line = نكزه زيوس. فقذف أحشاءه عليه.
prank-cucumber_guts = نكز زيوس خيار البحر فتلقّى أحشاءه في وجهه. بعض خيار البحر يقذف أعضاءه الداخلية ليشتّت المهاجم ثم ينمّيها من جديد. وتعيش أسماك صغيرة تُسمّى أسماك اللؤلؤ داخل مؤخرته.
prank-krill_scales-line = أوليمبوس: 0. الكريل: مئات ملايين الأطنان.
prank-krill_scales = وضع تريتون أوليمبوس في كفة الميزان وسربًا من الكريل في الكفة الأخرى. فارتفع أوليمبوس. يزن كريل القطب الجنوبي مجتمعًا نحو 500 مليون طن، ما يجعله من أكثر الحيوانات وفرة على الكوكب.
prank-sperm_whale_click-line = طَق.
prank-sperm_whale_click = أرعد زيوس. فردّ حوت العنبر بطقّة واحدة، وراح زيوس يتأكد أنه لم يُصب بالصمم. قد تبلغ طقّات حوت العنبر 236 ديسيبل تحت الماء، وهي أعلى صوت يصدره أي حيوان.
prank-hagfish_slime-line = الرؤوس الثلاثة كلها يا سربيروس.
prank-hagfish_slime = لطّخ الجلكي المخاطي سربيروس بالمخاط. الرؤوس الثلاثة كلها. ينتفخ مخاط الجلكي حتى 10000 ضعف حجمه في أقل من نصف ثانية، ويعقد الجلكي جسمه عقدة ليمسح المخاط عنه.
prank-osedax_mail-line = آسفون، أكلنا بريدك.
prank-osedax_mail = أكلت ديدان العظام حوت هاديس قبل أن يفتحه. ليس لديدان أوسيداكس فم ولا أمعاء: تغرس جذورها في العظم وتدع البكتيريا التي في داخلها تهضمه.
prank-lanternfish_glow-line = من يحتاج إلى الشمس؟
prank-lanternfish_glow = عند الغسق صعدت أسماك الفانوس وأضاءت البحر كله دون أي مساعدة من هيليوس. نحو ثلاثة من كل أربعة حيوانات في المحيط المفتوح تستطيع صنع ضوئها بنفسها، وطبقات أسماك الفانوس وغيرها من الحيوانات الصغيرة كثيفة لدرجة أن أجهزة السونار الأولى حسبتها قاعًا زائفًا.
prank-copepod_blush-line = ليس من أجلك يا سيليني.
prank-copepod_blush = صعدت مجدافيات الأرجل إلى ضوء القمر فاحمرّ وجه سيليني. اضطر تريتون أن يشرح أنها تصعد كل ليلة لتأكل وتنزل قبل الفجر لتختبئ من الأسماك. إنها أكبر هجرة يومية للحيوانات على الأرض.
prank-leatherback_fans-line = همّ. نادي معجبيك.
prank-leatherback_fans = أكلت السلحفاة الجلدية نادي معجبي سيليني من قناديل القمر، واحدًا تلو الآخر. تعيش السلاحف الجلدية على قناديل البحر تقريبًا وحدها، وحلقها مبطّن بأشواك تتجه إلى الخلف فلا يفلت منها شيء.
prank-coral_party-line = حسنًا، هذه فعلًا من أجلك.
prank-coral_party = أقامت المرجانيات حفلة تكاثر تحت البدر، وهذه المرة كانت فعلًا من أجل سيليني. كثير من مرجان الشعاب يطلق بيضه ونطافه معًا في الليالي القليلة نفسها بعد البدر.
prank-kelp_wheat-line = تجاوزتُ قمحك. مرتين.
prank-kelp_wheat = نما عشب البحر العملاق أعلى من قمح ديميتر الفائز بالجوائز وهي تنظر. يمكن أن ينمو عشب البحر العملاق نحو 60 سم في يوم واحد.
prank-tubeworm_farm-line = لا شمس. لا فم. حصاد عظيم.
prank-tubeworm_farm = عرضت الدودة الأنبوبية العملاقة مزرعتها على ديميتر: لا شمس ولا تربة ولا حتى فم. ليس للديدان الأنبوبية أمعاء أصلًا، والبكتيريا التي في داخلها تصنع الطعام من كيماويات الفوهة.
prank-yeti_dance-line = شكرًا على الدفء يا رئيس.
prank-yeti_dance = رقص سلطعون اليتي فوق "تسرّب المصهر" لهيفايستوس، يلوّح بمخالبه المشعرة ليزرع البكتيريا عليها. بعض سلطعونات اليتي تلوّح فعلًا بأذرعها فوق الفوهات لتغذّي البكتيريا التي تأكلها لاحقًا.
prank-pompeii_bath-line = حمّام لطيف.
prank-pompeii_bath = استرخت دودة بومبي في ماء يراه هيفايستوس أسخن من أن يعمل فيه. يستقر ذيلها في ماء تصل حرارته إلى 50 °م بينما يبرز رأسها الريشي في ماء حرارته نحو 22 °م.
## Accessibility
settings-tab-access = إمكانية الوصول
access-palette = الألوان
access-palette-standard = عادية
access-palette-safe = مناسبة لعمى الألوان
access-captions = ترجمة نصية للأصوات
access-reduce-motion = تقليل الحركة
access-high-contrast = واجهة عالية التباين
access-note = تغيّر الألوان المناسبة لعمى الألوان طبقات الخريطة وألوان أحداث السجل وحالات الأنواع. مع تقليل الحركة تنتقل الكاميرا إلى اللحظات المهمة فورًا بدلًا من الانزلاق. حجم الواجهة في صفحة العرض.
caption-arrived = نفخة محارة: نوع جديد يصل
caption-settled = رنين صافٍ: نوع يستقر
caption-left = نغمات هابطة: نوع يرحل
caption-goal = نفير من الأوليمب
caption-rumble = قاع البحر يهدر
caption-swirl = الماء يدوّم
caption-sparkle = بريق متلألئ
caption-call-humpback = غناء حوت أحدب من بعيد
caption-call-minke = صوت «بوينغ» لحوت المنك من بعيد
caption-call-gray = نداءات حوت رمادي من بعيد
caption-call-blue = أنين الحوت الأزرق العميق
caption-call-toadfish = سمكة العلجوم تطنّ
caption-call-grouper = سمكة الهامور تدوّي
caption-call-other = نداء بعيد
caption-life-crackle = يبدأ القاع بالطقطقة بالروبيان والسرطانات
caption-life-fish = تبدأ الأسماك بالنخير والقرع
caption-life-vent = حقل الفتحات يقرقر ويفور
caption-life-school = أسراب السمك تمرّ مسرعة
caption-life-otter = ثعلب ماء بحري يكسر صدفة
caption-life-seal = الفقمات تنبح
caption-life-dolphin = الدلافين تصفّر
caption-life-sperm = طقطقات حوت العنبر
caption-life-orca = الحيتان القاتلة تنادي

# Credits and about
credits-open = الشكر وحول اللعبة · v{ $version }
credits-title = الشكر وحول اللعبة
credits-version = الإصدار { $version }
credits-created-by = من صنع
credits-license = Sea Keeper برنامج حر ومفتوح المصدر بموجب رخصة MIT. يمكنك استخدامه ونسخه وتعديله ومشاركته.
credits-made-with = صُنعت باستخدام Rust ومحرك الألعاب Bevy.
credits-sounds = الأصوات
credits-sounds-body = أغاني الحيتان وجوقات الأسماك وطقطقة الروبيان ونباح الفقمات تسجيلات حقيقية من سماعات SanctSound المائية التابعة لـ NOAA في المحميات البحرية الوطنية الأمريكية، وهي ملك عام. أما بقية الأصوات فمُركّبة من نماذج لآلات يونانية قديمة.
credits-fonts = الخطوط
credits-fonts-body = النصوص مكتوبة بخطوط Noto من Google، بموجب رخصة SIL Open Font License.
credits-science = العلم
credits-science-body = أصوات الفقاعات تتبع نموذجًا فيزيائيًا لرنين الفقاعات عند تكوّنها.
credits-thanks = شكرًا
credits-thanks-body = لكل من يسجّل المحيط الحقيقي ويدرسه ويحميه، ولك لأنك ترعى هذا المحيط.
credits-software = البرمجيات مفتوحة المصدر
credits-software-body = { $count ->
    [one] بُنيت Sea Keeper على حزمة Rust واحدة مفتوحة المصدر. شكرًا لمؤلفيها.
    [two] بُنيت Sea Keeper على حزمتي Rust مفتوحتي المصدر. شكرًا لمؤلفيهما.
    [few] بُنيت Sea Keeper على { $count } حزم Rust مفتوحة المصدر. شكرًا لمؤلفيها.
    [many] بُنيت Sea Keeper على { $count } حزمة Rust مفتوحة المصدر. شكرًا لمؤلفيها.
   *[other] بُنيت Sea Keeper على { $count } حزمة Rust مفتوحة المصدر. شكرًا لمؤلفيها.
}
credits-licenses-file = النص الكامل لكل رخصة موجود في { $file } بجانب اللعبة.
