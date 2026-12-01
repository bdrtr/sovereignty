# 03 — Ekonomi, çağlar, lojistik

**Süre:** 8 hafta (1 Şub 2027 – 28 Mar 2027)
**Amaç:** Üç kaynaklı tam ekonomi, Çağ I–III, teknolojiler ve yol + Kâğnı ile çalışan lojistik ağı.
**Önceki dosya:** `02-cekirdek-prototip.md` · **Sonraki dosya:** `04-uluslar-teknoloji-deniz.md`

---

## Hafta 1–2: Motor altyapısı

- [x] `[MOTOR #4]` Fizik gövdesi olmadan uzamsal sorgu: fizikteki `spatial_hash`'i oyun mantığına aç ("10 m içindeki en yakın düşman", "şu dairedeki birimler") — fizik gövdeye bağlı olduğu için ayrı bir dizin: `gizmo_rts::PointGrid` (`within`, `nearest`; belirlenimci, eşitlikte anahtar), Gizmo C16ar
- [x] `[MOTOR #4]` Benchmark: 600 birimde her adımda sorgu süresi — 600 birim, dizin baştan kurulup her biri 10 m içindeki en yakın düşmanı sorunca adım başına 99 µs (`spatial_bench`)
- [x] `[MOTOR #13]` `NavGrid`'e hücre başına maliyet / hız çarpanı (yol hücreleri ucuz ve hızlı) — `NavGrid::set_speed_world`: rota hücrenin süresini sayar, ajan o zeminde o kadar hızlı (Gizmo C16as)
- [x] `[MOTOR #3]` Akış alanı (flow field) yol bulma: aynı hedefe giden grup için tek alan — `gizmo_ai::FlowField`; aynı karede aynı hücreye 8+ ajan yol isteyince bir alan kurulur, ızgara değişene dek saklanır (`FlowFields`) (Gizmo C16at)
- [x] `[MOTOR #3]` Grup ve dizi hareketi: önde yakın dövüşçü, arkada okçu, en yavaşın hızıyla — `gizmo_rts::formation::{slots, pace}`, `NavAgent::set_target_in_group`; duran ajan yürüyene yol verip yerine döner (`yielding`)
- [x] `[MOTOR #3]` Demo: 300 birim tek emirle karşıya yürür; `--test` geçiyor — `alay`: ırmağı iki sığlıktan geçen 300 asker, tek akış alanı, hepsi yerinde, en hızlısı en yavaşın hızında
- [x] `[MOTOR #18]` Genel graf yardımcıları: bağlılık, en kısa hat (`gizmo-rts` içinde) — `gizmo_rts::Graph`: `reachable`, `connected`, `components`, `shortest`; belirlenimci (Gizmo C16au)
- [x] `[MOTOR]` glTF malzeme adlarını koru: yükleyici şu an atıyor, oyun modelin `player_colour` yuvasını bulup oyuncu rengine boyayamıyor (2026-11-29, `preview` ile görüldü) — faz 1'de, birlikler oyuna model olarak girerken yapıldı: `GltfPrimitive::material_name`, kurulan parça malzemesinin adını taşıyor (Gizmo C16ap)
- [x] `[MOTOR]` Bir glTF modelini oyun güncellemesinden, çizici olmadan örnekle (bileşenle istenir, kare hazırlanırken kurulur; görüntüsüz testte de çalışır) — Sovereignty'nin birim/bina görüntüleri çalışırken doğuyor, `spawn_gltf` ise yalnız kurulumda çiziciyle çalışıyor (2026-11-29) — motorda zaten varmış: `GltfModel::new(yol)` taşıyan kök, sonraki karede kuruluyor; görüntüsüz testte veri olarak kalıyor (oyun orada kutu çiziyor)
- [x] `[OYUN]` Birlik ve bina modellerinde `player_colour` yuvasını sahibinin rengine boya — faz 1'de, modeller oyuna girerken: `view/models.rs` `player_colour` adlı parçayı sahibinin rengine boyuyor
- [x] `[MOTOR]` `STATUS.md` ve `CAPABILITY_GAPS.md` güncellendi — C16ar (uzamsal sorgu), C16as (zemin hızı), C16at (grup hareketi, `alay`), C16au (graf)
- [x] `[OYUN]` Hareketi flow field'a, hedef aramayı uzamsal sorguya geçir — hedef arama geçti: `combat::UnitGrid` her adım kurulur, en yakın düşman ondan sorulur (10 dakikalık maçın sonucu birebir aynı); hareket: birden çok birimli yürü emri `sim::march` ile dizi düzeninde, en yavaşın hızında, tek akış alanından; birimler yol veriyor

### Tasarım (paralel)
- [x] `[TASARIM]` Osmanlı mimari kiti (~40 parça): duvar, çatı, kapı, pencere, kubbe, süs — `tools/blender/kit_ottoman.py`, 42 parça (en ağırı tam minare, 552 üçgen), `docs/art/ottoman-kit.png`
- [x] `[TASARIM]` Osmanlı palet atlası (1024²) — `assets/textures/atlas_ottoman.png`: ortak 24 renk aynı hücrelerde, ulusun 8 rengi 40. hücreden (`palette.ron` `nations:`, yükte denetlenir)

---

## Hafta 3–4: Tam ekonomi ve çağlar

- [x] `[OYUN]` Altın: maden (2.500), Maden Kampı, toplama — başlangıç bölgesinde Merkez'in arkasında 1 maden (0,30/sn), Maden Kampı altın alır; köylü ızgarası artık iki inşa sayfası (R ekonomi, T askerî; binaların yeri `buildings.ron` `menu`)
- [x] `[OYUN]` Değirmen, Çiftlik (300 Y), yeniden ekim sırası — `sim::farm`: çiftlik üstünde yürünür, bitince sahibine ait tarla doğar (0,33/sn); tarla bitince Değirmen'de peşin ödenmiş ekim varsa yeniden ekilir, yoksa çiftlik kalkar; sağ tık kendi çiftliğinde tarlayı işletir
- [x] `[OYUN]` Teknoloji sistemi (veri tabanlı): ön şart, maliyet, süre, etki tipleri (çarpan, açma, dönüştürme) — `sim::tech`: binanın üretim kuyruğunda araştırılır (araştırırken birlik üretmez), çağ ve ön şart denetlenir, etkiler oyuncu başına değiştiriciler (`Stat` türlü, yazım hatası yükte reddedilir); çarpan ve ekleme çalışıyor, açma ve dönüştürme yükseltme hatlarıyla gelecek
- [x] `[OYUN]` Ekonomi teknolojileri: El Arabası, Tekerlekli Araba, Nüfus Sayımı, Çift Balta, Bıçkı Testeresi, Hızar, Saban, Sulama, Üç Tarla, Altın Madenciliği, Derin Galeri — hepsi `techs.ron`'da belgenin sayılarıyla; II ve III. çağınkiler çağ atlamayla açılır
- [x] `[OYUN]` Çağ atlama I → II → III: maliyet, süre, şart, Merkez meşgul — `data/ages.ron` + `sim::age`: Merkez kuyruğunda (U), şart karşılanmazsa nedeni söylenir ("iki farklı tür Kabile binası", Merkez sayılmaz), herkese bildirim; sonraki çağın binası/birliği o çağa kadar sunulmaz ve reddedilir; şeritte oyuncunun çağı
- [x] `[OYUN]` Çağ geçişinde binalar yeni modele geçer, can oranı korunur; bildirim ve müzik tetikleyici — `view::models`: bina sahibinin çağına uyan en geç `<tür>_<çağ>.glb` ile çizilir, çağ atlanınca yerinde değişir (can simülasyonun, değişmez); bildirim herkese gider. Müzik: oyunda henüz ses yok, ses gelince bildirimden tetiklenecek. Krallık Evi ve Merkezi kaba modelleri
- [x] `[OYUN]` Ahşap Çit (Çağ I, parça başına 2 O, 200 can): yol aracıyla aynı sürükle-döşe — motora `Placing::line` (sürükle, hücre başına hayalet, 4-bağlantılı hat; Gizmo C16av); `BuildLine` her hücreye temel atar, stok bitince durur; inşa edenler 8 m içindeki sıradaki temele geçer (çitin geri kalanı); askerî sayfada T
- [x] `[OYUN]` Krallık binaları: Okçu Meydanı, Ahır, Demirci, Pazar, Ahşap Sur ve Kapı, Ok Kulesi, Gözcü Kulesi yükseltmesi — hepsi oyunda: Okçu Meydanı okçu, Ahır hafif süvari yetiştirir; Ok Kulesi 8 m'ye ok atar (`sim::tower`); Gözcü Kulesi Krallık Çağı'nda yerinde Ok Kulesi'ne yükseltilir, can oranı korunur; Ahşap Sur hat olarak döşenir. Ahşap Kapı sahibinin birliklerine açık, ötekilere kapalı (motorda `NavGrid::set_gate_world`, Gizmo C16aw)
- [x] `[OYUN]` Birlikler: Kılıçlı, Sancaktar, İzci, Kervan — belgenin değerleriyle; Sancaktar 8 m içindeki dostlara +1 zırh verir (`aura`, üst üste binmez); İzci Merkez'den, Kılıçlı ve Sancaktar Kışla'dan, Kervan Pazar'dan (ticareti Pazar maddesinde). Belgede olmayanlar veride not edildi: üretim süreleri (birlik oyuna girerken belirlenir diyor), Kılıçlının piyade/bina bonusu (sayı yok, verilmedi)
- [x] `[OYUN]` Demirci teknolojileri (I. kademe): Demir Döküm, Sertleştirilmiş Oklar, Pul Zırh, At Zırhı, Deri Yelek — belgenin maliyet ve etkileriyle; savaş saldırı, menzil ve zırhı oyuncunun teknolojileriyle hesaplar (`Stat::Attack`, `Range`, `MeleeArmor`, `PierceArmor`). Araştırma süreleri belgede yok: 40 sn, veride not edildi
- [x] `[OYUN]` Yükseltme hatları I→II (Milis → Mızraklı, 100 Y + 75 A) ve II→III: sahadaki birlikler anında yeni modele geçer — `Convert` etkisi: hat birliğin binasında araştırılır; sahadakiler türünü değiştirir (can oranı korunur), bina yeni türü yetiştirir, kuyruktaki eski tür yeni olarak çıkar, görünüm modeli değişir. Mızraklı, Uzun Mızraklı, Uzun Kılıçlı, Arbaletli, Süvari Bölüğü (+%25 can/saldırı) ve kaba modelleri
- [x] `[OYUN]` Pazar: 100'lük takas, %3 fiyat kayması, 60 sn'de dengeye dönüş; Kervan ticareti; Ticaret Yolları teknolojisi (III: Kervan +%20 hız, +%10 altın) — `sim::market` (oyuncu başına fiyat, tamsayı mili-altın, Pazar ızgarasında al/sat) ve `sim::trade` (kendi pazarına sağ tık: kervan gidip gelir, eve her dönüşte mesafe × 0,4 altın). Belgede olmayan denge fiyatı (100) ve metre başına altın (0,4) `match.ron`'da not edildi; dost pazar +%30 ittifaklar gelince

### Tasarım (paralel)
- [x] `[TASARIM]` Osmanlı Çağ I ve II binaları: Merkez, Ev, Kışla, Kereste, Değirmen, Maden Kampı, Okçu Meydanı, Ahır, Demirci, Pazar — `tools/blender/ottoman_buildings.py` kitten kurar, kabul denetiminden geçer: 6 bina × 2 çağ + 4 Krallık binası (`assets/models/ottoman/`, `docs/art/ottoman-buildings.png`); oyuncunun ulusu var (`PlayerStart::nation`, faz 3'e dek Osmanlı) ve görünüm önce ulusun modelini arar
- [x] `[TASARIM]` Hasar durumu modelleri (%66, %33) — önce Merkez ve Ev — her iki çağda, `ottoman_buildings.py` ana modelden üretir (üst yüzlerin bir payı gider, kurum lekeleri, moloz); görünüm binayı can payına göre `_damaged1/_damaged2` ile çizer, yapım sürerken sağlam (`docs/art/ottoman-damage.png`). Kusur: büyük Kabile Merkezi'nin 1. durumu fazla sağlam görünüyor
- [x] `[TASARIM]` Kaynak düğümleri son hali: ağaç türleri, altın madeni, çalı, av hayvanları — `tools/blender/nodes.py`: meşe, çam, çınar (her ağaç kimliğine göre birini, hep aynısını gösterir), ahşap destekli maden ağzıyla altın madeni, meyve çalısı, geyik (`docs/art/resource-nodes.png`)

---

## Hafta 5–6: Lojistik

- [x] `[MOTOR #14]` Eğri boyunca araziye oturan şerit mesh üretimi (yol, ray, köprü için ortak) — `MeshData::ribbon` (Catmull–Rom, her metrede kesit, etek, boyuna tekrar eden doku) ve `AssetManager::terrain_height_at` (Gizmo C16ax)
- [x] `[MOTOR #14]` Demo + `--test` — `yol`: tepelerde patika ve taş yol, vadide köprü; üst yüz zeminden 0 mm sapıyor, etekler zeminin altında, güverte düz
- [x] `[OYUN]` Ana stok kuralı: Merkez'in 30 m çevresindeki bırakma anında hesaba geçer — `sim::depot` (`match.ron` `main_radius`)
- [x] `[OYUN]` Yerel depo: uzak kamp ve Ambar'da stok birikir (Ambar 600), üstünde sayaç — dolunca köylü bekler; sayaç binanın üstünde (`hud::stores`) ve seçim panelinde; kampların kapasitesi belgede yok, sınırsız
- [x] `[OYUN]` Ambar binası — her kaynağı alır, 600; Çağ II'den Kâğnı üretir (canı ve inşa süresi belgede yok: 1000, 40 sn)
- [x] `[OYUN]` Yol döşeme aracı: tıkla, sürükle, en kısa geçerli rota önerisi, canlı maliyet; köylüler hattı inşa eder — motorda `Placing::route` (boş hücrelerden en kısa yol, Gizmo C16ay); imlecin yanında parça sayısı ve maliyet; seçili köylüler bir uçtan öbürüne inşa eder
- [x] `[OYUN]` Patika (I, +%25) ve Taş Yol (II, +%50, taşıyıcılara +%75); `NavGrid` maliyetine bağla — biten parça hücresini hızlı zemin yapar (`sim::roads::pave`), Kâğnı ve Kervan yola 1,5 yatkın (`NavAgent::road_affinity`); yollar yıkılmaz; görünümde komşularıyla birleşen şerit
- [ ] `[OYUN]` Köprü (II, 12 m'ye kadar) — **Faz 4'e taşındı**: haritada henüz su yok; su katmanıyla (`[MOTOR #16]`) birlikte yapılacak
- [x] `[OYUN]` Kâğnı (60 kapasite) ve hat atama: kaynak deposu → hedef depo, otomatik mekik — `sim::haul`: kendi deposuna sağ tık, en çok tuttuğu kaynaktan yükler, en yakın ana depoya boşaltır, başka emre dek gider gelir; yükü modelinde görünür
- [x] `[OYUN]` Bağlı depo hesabı: Merkez'e yolla bağlı depolar (graf yardımcısıyla) — her adım yol hücreleri ve depolardan bir `gizmo_rts::Graph` kurulur; Merkez'e bağlı depo "bağlı" sayılır (L görünümünde sarı; Bölüm 8'in bölge bonusları bunu kullanacak) ama yerel stokunu korur: yükü yine taşıyıcılar getirir
- [x] `[OYUN]` Lojistiğe saldırı: taşıyıcılar öldürülebilir, depo yıkılınca kaynağın yarısı yağmalanır — binaya son vuranın sahibi yarısını alır (`StruckBy`)
- [x] `[OYUN]` Lojistik görünümü (L tuşu): hatlar, depo doluluğu, akış okları — `view::logistics`: Kâğnı hatları mavi çizgi ve yön okları, ana stoka yazan depolar yeşil, yerel depolar turuncu çerçeve, kapasiteli depoların altında doluluk çubuğu
- [x] `[OYUN]` Lojistik teknolojileri: Dingil Yağı, Büyük Ambar — Ambar'da; Kâğnı +%15 hız, yerel depo ×2 (`Stat::Capacity`); süreler belgede yok: 40, 60 sn

### Tasarım (paralel)
- [x] `[TASARIM]` Patika, taş yol ve köprü görselleri (şerit mesh için doku) — `tools/blender/roads.py`: patika (tekerlek izleri, çimen kenarı) ve taş yol (bordürlü kaldırım) dokuları, paletten; köprü Faz 4'e taşındı
- [x] `[TASARIM]` Ambar modeli; Kâğnı + öküz, yürüyüş ve yük boşaltma animasyonu — Ambar, Kâğnı + öküz, yürüyüş (at iskeletinde) ve `unload` klibi: öküz arkaya yaslanır, araba yükünü geriye döker; boşaltma 3 sn (sahibin kararı, 2026-12-01, `units.ron` `unload_time`)
- [x] `[TASARIM]` Kâğnı üstünde görünen yükler: kütük, çuval, altın sandığı — `cargo_*` kaba modelleri, görünüm yüke göre takar
- [x] `[TASARIM]` Köylü animasyonları son hali (7 animasyon) — belgedeki yedi iş: odun kesme, maden kazma (`mine`), çiftlik (`farm`), toplama, av kesme (`butcher`), inşa/onarım, yüklü yürüme (`carry`); oyun düğümün türüne göre seçer; `docs/art/villager-animations.png`. Kaba modelde: elde taşınan yük görünmüyor

---

## Hafta 7–8: Ölçüm ve toparlama

- [x] `[TEST]` 100 m uzak madende yöntem başına saniyede taşınan altını ölç; dokümandaki tabloyla karşılaştır — `docs/measurements.md`: köylü 0,086 / taş yolda 0,110 / Kâğnı 1,13 (belge 0,11 / 0,16 / 1,0; köylü satırları kazma süresini saymıyor). Yolda bulunan üç hata düzeltildi: rota düzeltme yolu terk ediyordu (Gizmo C16az), yol depoyu ana stoka ışınlıyordu, Kâğnı 3 sn yüklemiyordu
- [x] `[TEST]` 150 birimle PC'de 60 fps; değilse profil çıkar, düzelt — `--bench`: 151 birimde ortalama 135–136 fps, en kötü kare 15,3 ms, 16,7 ms'yi aşan kare yok (`docs/perf.md`)
- [x] `[TEST]` Sıcak yeniden yükleme ile 10 denge ayarı dene, sonuçları not et — ekonomi maçında 2. dakikada canlı yükleme yoluyla; sonuçlar `docs/measurements.md`. Bulunan hata: yükleme yalnızca yürüme hızını güncelliyordu (düğüm hızı/miktarı, taşıma, can vb. eski kalıyordu) ve teknoloji çarpanını siliyordu — `sim::reload` düzeltti
- [x] `[OYUN]` `--test`: 15 dakikalık ekonomi maçı (Çağ III'e ulaşan otomatik oyuncu) — `selftest/economist.rs`, onuncu denetim: Krallık 8:24, İmparatorluk 13:53, 22 köylü (`docs/measurements.md`)
- [x] `[OYUN]` Hata listesi temizliği — düzeltilenler: sıcak yükleme yalnızca hızı güncelliyordu ve teknolojiyi siliyordu; rota düzeltme yolu terk ediyordu (Gizmo); yol depoyu ana stoka ışınlıyordu; Kâğnı yüklemesi anındaydı; dar pencerede çağ yazısı stokun üstüne biniyordu; Kabile kışlası ile Merkez birbirine benziyordu; Krallık Merkezi'nin çeşmesi kapıyı örtüyordu; birimler düşmanı da itiyordu (artık yalnız kendi tarafını). Açık kalanlar sahibin kararına: süvarileri gövde genişliğinde ayırmak dövüş dengesini değiştiriyor (`docs/playtest.md`); Kâğnı boşaltma süresi belgede yok
- [x] `[TASARIM]` Simge seti v1: yeni bina, birlik, teknoloji simgeleri — 53 simge: 15 bina, 9 birim, 24 teknoloji, iki çağ, yükseltme, lojistik, taşıma (`docs/art/icons.md`, Artlist 480 kredi; beş hat teknolojisi birim simgesine rozetle `tools/ui/line_icons.py`). Kusur: Krallık Çağı tacında haç var, Osmanlı için yanlış — Faz 3'te ulus simgeleriyle

---

## Kapı — 04'e geçmeden önce

- [x] 15 dakikalık ekonomi oyunu oynanıyor; Çağ III'e ulaşılabiliyor — *kanıt:* `--test`'te otomatik oyuncu Krallık 8:24, İmparatorluk 13:53 (`docs/measurements.md`). Sahibin kendi oyunuyla denetimi sonraki fazlara ertelendi (sahip meşgul, 2026-12-01): 04'ün kapısında
- [x] Uzak madene taş yol + Kâğnı hattı çalışıyor; taşıma hızı belirgin şekilde artıyor — *kanıt:* 100 m'de köylü 0,086, taş yolda Kâğnı 1,075 altın/sn (12 kat; `sim::transport_tests`)
- [x] 150 birim PC'de 60 fps — *kanıt:* `--bench` 151 birimde 135–136 fps, en kötü kare 15,3 ms (`docs/perf.md`)
- [x] `[MOTOR #3]`, `#4`, `#13`, `#14`, `#18` motorda yayında, testleri geçiyor — *kanıt:* hepsi Gizmo `main`'de; motor kapıları 3926 test, 62 demo geçiyor (2026-11-30)
- [x] Osmanlı Çağ I–II binaları oyunda gerçek modelleriyle görünüyor — *kanıt:* `assets/models/ottoman/`, oyunda sahibinin ulusuna göre çizilir; hasar halleri Merkez ve evde (`docs/art/ottoman-buildings.png`)
