# 04 — Uluslar, teknoloji, deniz

**Süre:** 11 hafta (29 Mar 2027 – 13 Haz 2027)
**Amaç:** Dört ulus, Çağ IV, kuşatma, tüm teknolojiler, donanma ve raylı taşımacılık.
**Önceki dosya:** `03-ekonomi-caglar-lojistik.md` · **Sonraki dosya:** `05-egemenlik-sis-yapay-zeka.md`

---

## Hafta 1–2: Kalabalık animasyonu ve ulus sistemi

- [x] `[MOTOR #5]` Kalabalık animasyonu: GPU skinning veya animasyon dokusu (VAT) ile instanced karakterler — pişirilmiş GPU skinning: `CrowdAnimation` taşıyan modelin klipleri dosya başına bir kez saniyede 30 poz olarak pişirilir, her örnek yalnızca hangi iki poz arasında olduğunu söyler, köşe gölgelendiricisi eklemleri okur; bir türün bütün birlikleri tek çizim (Gizmo C16bc). Oyunda bütün animasyonlu birlikler (`view/models.rs`)
- [x] `[MOTOR #5]` Benchmark: 600 animasyonlu birim; `animation_lod` ile birlikte ölç — `--bench 600 --headless`, 586 birim: iskelet pozlama 2,9 ms (`animation_lod` açıkken) → 0,3 ms, ortalama kare 23,5 → 17,6–20,4 ms (`docs/perf.md`)
- [x] `[MOTOR #5]` Demo + `--test`, belgeler güncellendi — `kalabalik`: 400 yürüyen asker, kalabalık olarak 2 çizim / 6,7 ms, canlı pozlanarak 401 çizim / 9,1 ms; `STATUS.md`, `CAPABILITY_GAPS.md` C16bc
- [x] `[OYUN]` Ulus sistemi: `NationDef`'ten bonus uygulayıcı (çarpan, indirim, açma, özel bina) — `sim::nation`: ulusun etkileri teknolojininkilerle aynı yoldan (`sim::modifiers`); başlangıç stoku ve birlikleri, baştan geçen bonuslar, çağa bağlı bonuslar (`age_bonuses`), indirim (`Stat::Cost`), can çarpanı (`Stat::Hp`), av hızı, erken açma (`Unlock { id, age }`), ulusa özel birlik/bina ve yerine geçen bina (`replaces`); ızgara ulusun fiyatını ve sunduklarını gösterir. Yolda: Osmanlı'nın +50 altını veride vardı, hiç verilmiyordu
- [x] `[OYUN]` `data/nations/osmanli.ron`, `mogol.ron`, `bizans.ron`, `ingiltere.ron` — İngilizce adlarla: `ottoman`, `mongol`, `byzantine`, `england`; belgenin bugün karşılığı olan bonusları (başlangıç, kışla hızı, altın, süvari hızı, av, Kâğnı Çağ I'de, sur ve kule canı, ticaret altını, mızraklı ve hafif süvari indirimi, ambar kapasitesi, çiftlik indirimi ve hızı, okçu menzili çağ çağ). Karşılığı henüz olmayanlar (özel birlikler, Topane, taş kule, paketlenen binalar, vergi, av verimi, deniz, sanayi) her dosyada not edildi. Moğol "2 izci" toplamda iki diye okundu — sahibin onayına
- [x] `[OYUN]` Ulus seçim ekranı (geçici) — `hud::nation_choice`: pencere önce bu panelle açılır; solda oyuncunun, sağda rakibin ulusu, her ulusun altında tarzı (`description`, veride) ve bonusları etkilerinden okunarak; Start test düellosunu bu uluslarla başlatır. `--nations mongol,england` ekranı atlar. `--test`'in 11. kontrolü fareyle seçip başlatır; `cargo test` dört ulusu birbirine karşı birer dakika oynatır

### Tasarım (paralel)
- [x] `[TASARIM]` Moğol mimari kiti + palet atlası — `tools/blender/kit_mongol.py`, 42 parça (dört boy ger, kurulan ger iskeleti, Han'ın iki katlı altın taçlı çadırı, arabada ger ve paketli ger, tuğlar ve dokuz tuğ, ağıl, kazık palanka ve kapısı, gözetleme kulesi, kamp eşyaları); paletin `mongol` bölümünde 8 renk, `atlas_mongol.png`; `docs/art/mongol-kit.png`
- [x] `[TASARIM]` Ortak birliklere ulus varyantları: başlık, kalkan, kumaş (Osmanlı ile başla) — `blockout.Dress`: ortak birlik tarifleri bir giysi alır; Osmanlı'nınki (`tools/blender/units_ottoman.py`) 12 birlikte: sarıklı külah, sarık, sarıklı çiçak miğfer, yuvarlak kalkan, kaftan eteği ve kuşak, sorguç (`docs/art/ottoman-units.png`). Oyun birliği sahibinin ulusunun giysisiyle çizer (`Look::unit`). Diğer üç ulusun giysisi kendi kitleriyle gelir

---

## Hafta 3–4: Çağ IV, Kale ve kuşatma

- [x] `[OYUN]` Çağ IV (Egemenlik) geçişi; şart: 1 Kale + 1 Üniversite — `data/ages.ron`: 1.200 Y + 800 A, 150 sn, `Buildings([castle, university])`; Kale ve Üniversite veride (maliyet, can, inşa, Kale 14×14 m, +10 nüfus, 12 m görüş; Üniversite'nin tabanı belgede yok, kışlanınki alındı). Köylü ızgarasına üçüncü sayfa: İmparatorluk binaları (Y), içinde sunulan bir bina varken görünür. Eksik şart adıyla söylenir: "The Sovereignty Age needs a Castle and a University". Kale'nin okları, sığınağı ve ulus birliği bir sonraki maddede; ikonlar haftanın binalarıyla tek sayfada
- [x] `[OYUN]` Kale: ulus özel birliği, +10 nüfus, ok, 20 birlik sığınma — Kale 4 ok birden atar (6 hasar, 8 m: belge sayı vermiyor, ok kulesinin değerleri; `Attack.shots`). Yeniçeri, Mangudai, Katafrakt, Uzun Yaycı veride (belgenin maliyet, can, saldırı, menzil, hız, zırh, bonusları); her ulusun `unique_unit`'u, Kale yalnız oyuncunun ulusununkini sunar; özel kuralları (yarı zırh, koşarken atış…) ve modelleri "özel birlikler" maddesinde. Sığınma: `sim::garrison` — Kale 20 (köylü, piyade, okçu, süvari), Merkez 10 köylü; kendi binana sağ tık (taşıyıcı yoksa) içeri sokar, ızgarada "Let out N" (L) çıkarır, bina yıkılınca içerdekiler aynı kimlikle, aynı canla çıkar; içerdekiler nüfusta sayılır, savaşa girmez; panelde "Sheltering 4 of 20". Merkez'in okları (belgede "ok atar", sayı yok) ve içerdekilerin ok sayısını artırması belgede yok: bırakıldı
- [x] `[OYUN]` Üniversite, Tapınak (Osmanlı'da Külliye), Topane, Taş Sur ve Kapı, Taş Kule — veride belgenin maliyet, can, inşa süresiyle; İmparatorluk sayfasında (Y). Külliye Osmanlı'nın `unique_building`'i, Tapınak'ın yerine ve onun yuvasında (bir ulusun kendi binası değiştirdiğinin yuvasını paylaşabilir); fiyatı belgede yok, Tapınak'ınki. Topane Çağ IV, Osmanlı'ya Çağ III'te (`Unlock`). Taş Sur/Kapı ahşabınki gibi çizgi ve kapı; Taş Kule 9 hasar 9 m, Ok Kulesi Çağ III'te ona yükseltilir. Tabanlar belgede yok: 8×8 m (kışla/pazar). Gri kutuları `blockout.py`'de (Kale dahil). Bekleyenler: Tapınak'ın Rahibi ve Topane'nin Topu birlikler maddesinde; "kuşatmasız yıkılması zor" / "kuşatmaya dirençli" kuşatma maddesinde (bina zırhı); Üniversite teknolojileri ve Külliye'nin iyileştirmesi hafta 5–6'da
- [x] `[OYUN]` Birlikler: Ağır Süvari, Rahip/Şifacı, Koçbaşı, Mancınık, Top — veride belgenin maliyet, can, saldırı, menzil, hız, zırhıyla (Koçbaşı −2/180); Ahır Ağır Süvari, Tapınak ve Külliye Rahip, yeni Kuşatma Atölyesi (Çağ III, İmparatorluk sayfası) Koçbaşı ve Mancınık, Topane Top yetiştirir. İyileştirme: `sim::heal` — duran Rahip 9 m içindeki en yakın yaralı dost birliği saniyede 1 can iyileştirir, kuşatma araçlarını değil. Eğitim süreleri, kuşatmanın vuruş aralıkları ve mermi hızları belgede yok: ayarlandı, veride notlu. Ağır Süvari ve Rahip iskeletli gri kutu; kuşatma araçları iskeletsiz gri kutu (modelleri tasarım maddesinde). Binaya hasar, alan hasarı, Mancınık'ın en kısa menzili sıradaki kuşatma maddesinde
- [x] `[OYUN]` Kuşatma: binaya hasar, alan hasarı, en kısa menzil, kurulma/toplanma — `sim::siege`; saldırıya `building_damage` (Koçbaşı binaya 40, Top 100), `area` (Mancınık 1,5 m, Top 1 m: belgede yok), `min_range` (Mancınık 4 m; içindekini bırakır, emirli hedeften geri çekilir), `setup` (Mancınık 3 sn kurulur, yürümeden önce 3 sn toplanır: belgede yok). Binalara zırh: Kale, Taş Sur/Kapı/Kule 6/10 ("kuşatmasız yıkılması zor"; sayı belgede yok) — kılıç 3, ok 1 vurur. Her bina `building` etiketi taşır (bonuslar için). İpuçları kuşatma ve bina zırhını söyler
- [x] `[OYUN]` Bina hasar durumları ve Voronoi yıkım (`Breakable`); parçalar 4 sn'de kaybolur — her binanın iki hasar modeli var (Osmanlı kiti ve tüm blockout'lar, tarla ve çit hariç; `tools/blender/damage.py`); yıkılan bina görünümde ayak izi boyutunda bir bloğa dönüşüp motorun Voronoi kırılmasıyla parçalanıyor (`src/view/ruin.rs`; zırhlıysa taş grisi, değilse ahşap), parçalar yere düşüp 4 sn'de kayboluyor. Fizik yalnız görünümde, simülasyona dokunmuyor; 32 parçalı kırılma 5,8 ms. Tarla yıkıntı bırakmıyor
- [x] `[OYUN]` Yükseltme hatları III→IV — Teberdar, Muhafız, Ağır Arbaletli, Elit Hafif Süvari, Zırhlı Süvari veride (Egemenlik Çağı): alttaki kademenin canı ve saldırısı %25 fazlası, yukarı yuvarlanmış; maliyet ve eğitim süresi alttakinin (belge birimin değerini vermiyor). Hat teknolojileri birliği yetiştiren binada, 400 Y + 300 A (belge), 80 sn (belgede yok); her biri III'ünü ister (Zırhlı Süvari'nin III'ü yok). Sahadakiler anında dönüşür, bina yeni birliği yetiştirir. Gri kutular ve Osmanlı giysisi (`docs/art/ottoman-units.png`); ikonlar ikon sayfasıyla
- [x] `[OYUN]` Harika binası (zafer koşulu 05'te) — veride belgenin değerleriyle: Çağ IV, 1.000 Y + 1.000 O + 1.000 A, 8.000 can, 300 sn; İmparatorluk sayfasında (V). Tabanı belgede yok: 16×16 m (Kale'den büyük); zırhı yok. Tek bina, her ulusun görünüşü kendi modelinden (Büyük Cami tasarım maddesinde); şimdilik herkesin gri kutusu: basamaklı kaide, kurşun kubbe, dört köşe kulesi, iki hasar durumu. +3 EP/sn, harika zaferi ve "başka oyuncunun sancağına 20 m'den yakın kurulamaz" bölgelerle 05'te. Yıkıntı: İmparatorluk Çağı ve sonrasının binaları taş grisi dağılır (belge: çağ malzemeyi değiştirir)

### Tasarım (paralel)
- [x] `[TASARIM]` Bizans mimari kiti + palet atlası — paletteki 8 Bizans rengi (bantlı tuğla, kireçtaşı, kumtaşı, turuncu kiremit, imparatorluk moru, porfir, mermer, zeytin yaprağı) ve `atlas_byzantine.png`; `tools/blender/kit_byzantine.py`: 42 parça, hepsi bütçede. Taş bantlı tuğla duvarlar (bantlar her katta aynı yükseklikte, yan yana duvarlarda kesintisiz), başkentin kumtaşı duvarı (bantlar ters), yuvarlak kemerli pencere, kapı, üçlü pencere, kör kemer; alçak beşik çatılar, beşik tonoz, piramit kule çatısı; on iki köşeli pencereli kasnak üstünde kiremit ve kurşun kubbe, harikanın on altı pencereli büyük kubbesi, yarım kubbe, apsis, narteks; kara surları, dış sur, kare ve sekizgen kule, yaldızlı kapılı büyük kapı, ilk çağın gözetleme kulesi; sütun ve kemerli revak, porfir anıt sütun, *phiale*, bilezik taşı; oyuncu renginde çizgili tente, tezgâh, *labarum*; zeytin, servi, asma, amforalar, araba. Çizim `docs/art/byzantine-kit.png`. Bilinen: oyunun kamerasından beşik çatının çoğunlukla ön yüzü görünüyor; Bizans binaları (kitten kurulanlar) ayrı madde değil, ilk ihtiyaç duyulduğunda
- [x] `[TASARIM]` Çağ III–IV Osmanlı binaları; Kale, Topane, Külliye, Büyük Cami (harika) — Osmanlı kitinden (`ottoman_buildings.py`), iki hasar durumuyla, `assets/models/ottoman/`: Kale (hisar: dört yuvarlak kule, mazgallı sur, derin kapı, kurşun çatılı burç, sancaklar; 1.766 üçgen), Topane (bantlı taş döküm hanesi, iki kubbe, iki ocak bacası, kapıda yeni dökülmüş top ve gülleler), Külliye (kubbeli harim, üç kubbeli son cemaat yeri, köşede minare), Büyük Cami (basamaklı mermer kaide, kasnaklı büyük kubbe, önünde ve arkasında yarım kubbe, köşe kubbecikleri, revak, dört minare; 2.038 üçgen, LOD 1 881). Harika tek bina, Osmanlı'nın görünüşü bu; diğer uluslar kendi kitleriyle. Çizim `docs/art/ottoman-empire-buildings.png`; `ottoman_buildings.py -- --sheet` artık bina sayfası çizer. Hasarda düşen yüzün isi havada asılı kalıyordu: düzeltildi, tüm Osmanlı hasar modelleri yeniden üretildi. Bilinen: hasarlı kubbelerin delikleri damalı görünüyor; yıkılan bir direğin bayrağı havada kalabiliyor
- [x] `[TASARIM]` Kuşatma araçları: Koçbaşı, Mancınık, Top — her ulusun ortak modelleri (`blockout.py`, 400–670 üçgen): Koçbaşı boyalı deri çatılı, kütük iki iple asılı, demir başlı; Mancınık burgulu halat demeti, A çatkı, yastıklı vuruş kirişi, çıkrık, kalkan; Top bronz halkalı namlu, demir şeritli tekerlekler, boyalı yanaklar, yere dayanan kuyruk. Her biri kendi iskeletinde (`rig_ram`, `rig_mangonel`, `rig_cannon`), kemik adları ortak: klipler `idle`, `walk` (tekerlekler döner), `death` (yana devrilir), `attack` saldırı aralığı uzunluğunda (Koçbaşı kütüğü geri çekip vurur, düz kalır; Mancınık kolu kirişe fırlatır, çıkrıkla geri sarar; Top geri teper, namlu kalkar, yerine itilir). Film şeritleri `docs/art/{ram,mangonel,cannon}-animations.png`; siluet sayfaları artık sayfalanıyor (6×3)

---

## Hafta 5–6: Uluslar ve teknolojiler

- [x] `[OYUN]` Özel birlikler: Yeniçeri, Mangudai, Katafrakt, Uzun Yaycı — sayıları Kale maddesinde veriye girmişti; belgenin özel kuralları şimdi: Yeniçeri hedefin zırhının yarısını yok sayar (`armour_ignored: 0.5`, binada da), Mangudai hareket ederken ateş eder (`on_the_move`: yürüme emriyle giderken menzile giren en yakın düşmana durmadan, yolundan sapmadan atar), Katafrakt mızraklılardan aldığı bonus hasarın yarısını alır (`bonus_taken: [(from: "spearman", share: 0.5)]`; hasar formülü artık saldıranın etiketlerini de bilir). Uzun Yaycı'nın belgede sayılarından (11 m) başka kuralı yok. İpuçları kuralları söyler. Dört test (`sim::unique_tests`), biri kural kapalıyken Mangudai'nin ateş etmediğini doğrular. Görünüş: yürürken atan Mangudai `walk` klibinde kalır; at üstünde atış klibi modeller maddesinde
- [x] `[OYUN]` Süper birlikler ve sınırları: Şahi Topu, Keşik Muhafızı, Rum Ateşi Sifonu, Kraliyet Şövalyesi — veride belgenin değerleriyle, Çağ IV, her biri ulusunun `super_unit`'u: Şahi Topu (Kale, en fazla 2; 120 alan hasarı, 18 m), Keşik (Kale, 3; öldürdüğü her birlikte +10 can: `heal_on_kill`), Rum Ateşi Sifonu (Kuşatma Atölyesi, 3; 5 m'lik koniye saniyede 25: `cone`, konideki her düşman birliği de yanar), Kraliyet Şövalyesi (Kale, 3; 10 m içindeki dostlara +%10 saldırı: aura artık zırh da saldırı payı da verebilir, şövalyenin kendisi dahil — sancaktarınki gibi). Sınır (`limit`): duran, sığınan ve eğitimdeki birlikler sayılır; sınıra gelince eğitim reddedilir ("You may have no more than three of these"), ızgaradaki düğme soluklaşır ve "(at most 3)" der, tekrar modu da durur. Belgede olmayanlar ayarlandı, veride notlu: Şahi'nin vuruş aralığı (8 sn), alanı (2 m), zırhı (Top'unki); Sifon'un koni açısı (60°), hızı (Koçbaşı'nınki), zırhı (Mancınık'ınki), yanma yakın zırha karşı; eğitim süreleri. Şahi binaya da 120 vurur (belge ×2 demiyor). Ulus seçim ekranı süper birliği söyler. Bulunan hata: tekrar modu ilk birimi seçerken ulusa bakmıyordu (Moğol Kale'si Yeniçeri sıraya koyardı): düzeltildi. Altı test (`sim::super_tests`). Modeller tasarım maddesinde; o zamana dek yer tutucu gövde
- [x] `[OYUN]` Özel binalar: Külliye, Ordugâh (taşınabilir), Tema Kalesi, Tepe Kalesi — her biri ulusunun `unique_building`'i. Külliye: 15 m içindeki (tabanın kenarından) dost birlikler savaş dışında saniyede 2 iyileşir (binaya `heal`; "savaş dışında" = hedefi yok ve 5 sn'dir yara almadı: belgede süre yok), kuşatma araçları değil, iki Külliye üst üste binmez. Ordugâh (Moğol, Çağ II, 350 O): Kışla, Okçu Meydanı ve Ahır'ın altı birliğini yükseltme hatlarıyla tek binadan eğitir; ızgara dörtten fazla birliği orta sıraya (F, H) taşır; paketlenip taşınması sıradaki maddede. Tema Kalesi (Bizans, Çağ II, 300 O + 100 A): 3 ok, Milis hattı. Tepe Kalesi (İngiltere, Çağ I, 200 O): 2 ok, görüş gözetleme kulesininkinden 4 m fazla (18 m). Belgede olmayan can, inşa süresi, taban, okun gücü ve menzili (ok kulesininki: 6, 8 m) ayarlandı, veride notlu; üçü askerî sayfanın 9. yuvasında (iki ulusun kendi binası bir yuvayı paylaşabilir). Bölge vergileri (Külliye +%15, Tema +%10) bölgelerle 05'te. Ulus seçim ekranı ulusun binasını da söyler. Dört test (`sim::own_buildings_tests`); modeller tasarım maddelerinde (Külliye'ninki hazır)
- [x] `[OYUN]` Moğol taşınabilir binalar: paketle, taşı, 20 sn'de kur — Moğol ulus dosyasında `packs`: Ev, Kışla, Ahır, Okçu Meydanı ve Ordugâh. Seçili binada J "Pack up": 5 sn paketlenir (belgede süre yok, notlu), bu sırada eğitmez; bir şey eğitirken paketlenmez. Paketlenince yerden kalkar, yerine "Packed Building" birimi çıkar (kağnı hızında, 240 can, nüfus almaz; belgede yok, notlu) ve binanın can payını taşır; ev paketlenince nüfus yeri gider. Paketli birimde R "Set up": hayalet yerleştirilir, birim oraya yürür ve işçisiz 20 sn'de kendini kurar, taşıdığı can payıyla; yer doluysa paketli kalır, oyuncuya söylenir. %20 eksik can, beş binaya ulus bonusu olarak. Paketleme durumu `state_hash`'te. Üç test (`sim::packing_tests`). Paketli binanın ve paketlenen binanın görünümü yer tutucu (paketlenirken binada bir işaret yok: modeller tasarım maddesinde)
- [x] `[OYUN]` Askerî teknolojiler: Demirci II–III. kademe, Talim, Seferberlik, Nallama, Kan Hattı, Başparmak Halkası, Barut Döküm, Fitil, Kuşatma Mühendisliği — 18 teknoloji belgenin maliyet ve etkileriyle `techs.ron`'da. Demirci'nin beş teknolojisinin II. kademesi Çağ III, III. kademesi Çağ IV'te, her biri bir öncekinden sonra (Demir Döküm +1/+2, öbürleri her kademe +1). Talim (Kışla II) piyade üretimi %25 hızlı; Seferberlik (Kışla III) piyade %10 hızlı; Nallama (Ahır II) süvari %10 hızlı; Kan Hattı (Ahır III) süvari +20 can (can artık eklenebilir de; sahadakiler payıyla güncellenir); Başparmak Halkası (Okçu Meydanı III) okçular %15 hızlı atar — oyunda atış zaten ıskalamaz, notlu; Barut Döküm (Tophane IV) `gunpowder` etiketlilere (Yeniçeri, toplar) %20 hasar; Fitil (Tophane IV) onların atışı %25 hızlı; Kuşatma Mühendisliği (Atölye IV) kuşatmaya +1 m menzil, binalara %20 fazla. Yeni statlar: `AttackSpeed` (aralık bölünür), `BuildingAttack`; `Attack` artık çarpan da alır. Belgede araştırma süresi yok: Çağ II 40, III 60, IV 80 sn (notlu). Beş test (`sim::military_tech_tests`). Simgeler yok (simge maddesinde)
- [x] `[OYUN]` Savunma teknolojileri: Bekçi Feneri, Mimarlık, Balistik, Mazgal, Kızgın Yağ, Kimya, Şifa Ustalığı, Burcu Sağlamlaştırma — yedisi veride ve işliyor: Bekçi Feneri (Merkez II) Merkez ve kulelere +3 m görüş (binaların görüşünü savaş sisi okuyacak, 05); Mimarlık (Üniversite III) binalara %10 can, %20 hızlı inşa; Mazgal (III) kule ve Kale'ye +1 ok; Kızgın Yağ (III) sura yakın dövüşle vuran her darbede 4 alır (belgede miktar yok: bir Milis darbesi, notlu; kapı da sur); Kimya (III) birim ve binaların her delici saldırısına +1, Barut Döküm ve Fitil'in ön şartı; Şifa Ustalığı (Tapınak III) Rahip ve Külliye iki kat iyileştirir — Osmanlı bunu Külliye'de araştırır (bir binanın yerine geçen ulus binası onun teknolojilerini de araştırır); Burcu Sağlamlaştırma (Kale IV) Kale'ye %25 can, kuşatmadan %20 az hasar. Yeni statlar: `Sight`, `BuildSpeed`, `Shots`, `PierceAttack`, `HealRate`, `MeleeRecoil`, `SiegeDamageTaken`; her birim `unit`, her bina `building` etiketine de uyar. **Balistik girmedi:** oyunda ok ve mermi hedefe güdümlü gider, hiç ıskalamaz; "hareketli hedefi kestirir" ancak atışlar ıskalayabilirse anlam taşır (Başparmak Halkası'nın "hiç ıskalamaz"ı da öyle) — ıskalama olsun mu, sahibin kararı. Divan (bölgeler) ve Kutsal Sancak (sancak noktaları) 05'te. Altı test (`sim::defence_tech_tests`)
- [ ] `[TASARIM]` Eksik 4 ulus teknolojisini dokümanda tanımla (her ulusa biri III, biri IV; şu an ulus başına yalnız biri yazılı) — **öneri olarak belgede, sahibin onayını bekliyor** (2026-12-03, Bölüm 6'daki "Ulus teknolojileri" paragrafının altına tablo): Topçu Ocağı (Osmanlı IV), Tümen (Moğol III), Theodosius Surları (Bizans IV), Magna Carta (İngiltere IV); var olan dördüne çağ ve maliyet: Devşirme III, Nerge IV, Tema Sistemi III, Yay Kanunu III
- [ ] `[OYUN]` Ulus teknolojileri (her ulusa 2, toplam 8): Devşirme, Nerge, Tema Sistemi, Yay Kanunu + yukarıda tanımlanan 4'ü

### Tasarım (paralel)
- [ ] `[TASARIM]` İngiltere mimari kiti + palet atlası
- [ ] `[TASARIM]` 4 özel birlik ve 4 süper birlik modeli + animasyonları
- [ ] `[TASARIM]` 4 ulusun sancak motifleri (hilal, tuğ, Bizans, aslan)

---

## Hafta 7–9: Deniz ve donanma

- [ ] `[MOTOR #16]` Su katmanında yol bulma: sığ/derin, kıyı algılama, gemi çarpışmadan kaçınma
- [ ] `[OYUN]` Köprü (II, 150 O 75 A, 12 m'ye kadar, 1200 can) — Faz 3'ten taşındı: su olmadan anlamı yok
- [ ] `[MOTOR #17]` Hafif yüzdürme: kinematik gövde + görsel sallanma; batarken `FluidZone` tam fiziğe geçiş
- [ ] `[MOTOR #17]` Benchmark: 50 gemi; demo + `--test`
- [ ] `[OYUN]` Kıyı test haritası: deniz, sığlık, derin su
- [ ] `[OYUN]` Liman, Tersane, Kıyı Kulesi
- [ ] `[OYUN]` Gemiler: Balıkçı Teknesi, Nakliye Gemisi, Ticaret Gemisi, Kadırga, Ateş Gemisi, Kuşatma Gemisi, Kalyon
- [ ] `[OYUN]` Balık kaynağı: sığlık (800 Y), açık deniz sürüsü (1.200 Y)
- [ ] `[OYUN]` Çıkarma: bindir, yanaş, 10 birlik 5 sn'de iner; batan nakliyede birlikler ölür
- [ ] `[OYUN]` Gemi onarımı (Liman/Tersane yakınında 2 can/sn)
- [ ] `[OYUN]` Kara–deniz ateşi: okçu ve kuleler gemiye, gemiler kıyıya
- [ ] `[OYUN]` Deniz lojistiği: iki Liman arası Nakliye hattı (200 kapasite)
- [ ] `[OYUN]` Denizcilik teknolojileri: Balık Ağı, Pusula, Ticaret Filosu, Kalafat, Uzun Kürek, Deniz Topçuluğu

### Tasarım (paralel)
- [ ] `[TASARIM]` Liman, Tersane, Kıyı Kulesi (4 ulus)
- [ ] `[TASARIM]` 7 gemi modeli; ulusa göre yelken deseni ve sancak
- [ ] `[TASARIM]` Gemi animasyonları: kürek, yelken, batma
- [ ] `[TASARIM]` Su ve kıyı görünümü (PC tam, mobil/web sade)

---

## Hafta 10–11: Raylar ve toparlama

- [ ] `[MOTOR #15]` Ray hareketi: hat grafiği, makas, blok sinyali (vagonlar çarpışmaz)
- [ ] `[MOTOR #15]` Demo + `--test`, belgeler güncellendi
- [ ] `[OYUN]` Vagon Rayı döşeme (yol aracını genişlet), parça başına 150 can, yıkılabilir
- [ ] `[OYUN]` İstasyon (1.500 depo), Atlı Vagon (150 kapasite, 7 m/sn)
- [ ] `[OYUN]` Makas ve Demir Ray teknolojileri
- [ ] `[OYUN]` Ulusların deniz ve lojistik bonusları
- [ ] `[TEST]` Her ulusla 1 iç test maçı (toplam 4); "her ulus farklı hissettiriyor mu?" notları
- [ ] `[TEST]` Kıyı haritasında kara–deniz maçı

### Tasarım (paralel)
- [ ] `[TASARIM]` Ray, istasyon, Atlı Vagon modelleri ve animasyonu
- [ ] `[TASARIM]` İlk müzik temaları (4 ulus × başlangıç teması)
- [ ] `[TASARIM]` Bizans, Moğol, İngiltere Çağ I–IV binalarının eksikleri

---

## Kapı — 04'ü bitirmek için

- [ ] 4 ulus oynanabiliyor ve iç testte her biri farklı hissettiriyor
- [ ] Kuşatma ve parçalanarak yıkım çalışıyor
- [ ] Donanma ve çıkarma çalışıyor; Kıyı haritasında kara–deniz maçı oynandı
- [ ] Ray hattı + Atlı Vagon çalışıyor, vagonlar çarpışmıyor
- [ ] `[MOTOR #5]`, `#15`, `#16`, `#17` motorda yayında, testleri geçiyor
- [ ] 600 birim + 30 gemide PC'de 60 fps
- [ ] *03'ten ertelendi (sahip meşgul, 2026-12-01):* sahip 15 dakikalık ekonomi oyununu kendi oynar, Çağ III'e ulaşır; Krallık Çağı'nın 8. dakikada gelmesi geç mi, karar verir (`docs/measurements.md`'deki denge denemeleri)
