# 05 — Egemenlik, sis, yapay zekâ

**Süre:** 8 hafta (14 Haz 2027 – 8 Ağu 2027)
**Amaç:** Oyunu oyun yapan sistemler: bölgeler, Egemenlik Puanı, savaş sisi, mini harita, gerçek haritalar ve yapay zekâ rakip.
**Önceki dosya:** `04-uluslar-teknoloji-deniz.md` · **Sonraki dosya:** `06-mobil-ve-web.md`

---

## Hafta 1–2: Arazi, sis ve mini harita

- [x] `[MOTOR #8]` `Terrain`'i genişlet: boyanabilir zemin (`dunya`daki arazi gölgelendiricisinden), bina için düzleştirme (yükseklik, kodda üretme ve `terrain_collider` zaten var) — Gizmo `d80f5cfb`: yeni `gizmo-terrain` (çizimsiz, sunucuda da çalışır: `HeightField`, `flatten` ile taban düzleme + yumuşak geçiş bandı, `GroundPaint` 5 katman), `gizmo-renderer::ground` + `ground.wgsl` (dunya'dan genelleştirildi), demo `zemin --test`, STATUS ve CAPABILITY_GAPS §C16bg (2026-12-06). *Yapılmadı: döndürülmüş taban, parçalı zemin, kaydetme; 1 m aralıkta yeniden yükleme takılıyor (indeksli `MeshData` önerildi).*
- [x] `[MOTOR #6]` 3B savaş sisi: oyuncu başına görüş ızgarası (2 m) ve üç durum (keşfedilmemiş / keşfedilmiş / görünür); ızgarayı motordaki `FogOfWar` çizimine bağla (çizim 2026-11-27'den beri var) — Gizmo `62d6bdf7`: `gizmo_rts::sight::SightGrid` (çizimsiz, tamsayıyla belirlenimci, 400 kaynak ~115 µs), `gizmo::rts::sight_to_fog_of_war`; demo `sis --test` (2026-12-06).
- [x] `[MOTOR #6]` Görünmeyen birimleri çizmeme; keşfedilmiş alanda binaların "hayalet" kopyası — Gizmo `62d6bdf7`: `IsHidden` olan tıklanmıyor, kutuyla seçilmiyor, halka ve can çubuğu almıyor; hayalet oyunun durumu sayıldı (motor `state_over` veriyor), oyunda `view::fog` (2026-12-06).
- [x] `[MOTOR #7]` Mini harita bileşeni: simgeler, sis, bölge renkleri, tıkla/dokun → kamera oraya (viewport'lu kamera ve çalışırken boyanan sprite üstüne) — Gizmo `9e6568c0`: `gizmo_rts::minimap` (katmanlı tuval: zemin, bölge rengi, sis, simgeler, kamera çerçevesi; 256² yeniden boyama ~0,14 ms), `gizmo::rts::minimap_*` (ekran sprite'ı, tık/sürükle → dünya noktası, sağ tık → emir, üstündeki tık dünyaya geçmiyor); demo `harita --test`. Oyunda `hud::minimap`: sol altta 200 px, saniyede 5 boyanıyor; tık/sürükle kamerayı götürüyor, sağ tık seçimi gönderiyor (2026-12-06). *Dokunmatikte sağ tık yok: emir için oyunun kendi hareketi gerekecek (Gizmo §C16bi).*
- [x] `[MOTOR]` Demolar + `--test`, belgeler güncellendi — `zemin`, `sis`, `harita` demoları `--test` ile; STATUS ve CAPABILITY_GAPS §C16bg, §C16bh, §C16bi (2026-12-06).
- [x] `[OYUN]` Görüş yarıçapları (veriden), yükseklikte +2 m, saniyede 5 güncelleme — `sim::sight`: birimler ve bitmiş binalar verideki görüşle (+teknoloji), tepede (ovadan ≥2 m) +2 m, saniyede 5 kez, durum özetinde; %75 uyarısında Merkez herkese 60 sn görünüyor; `view::fog`: sis dokusu (keşfedilmemiş siyah, keşfedilmiş gri, kenarı yumuşatılmış), görünmeyen düşman birimi ve oku gizli, görülmüş düşman binası son görüldüğü gibi donuk, görüş dışında yıkılan hayalet olarak kalıyor; testler `sim::sight`, `view::fog` (2026-12-06).
- [x] `[OYUN]` Yükseklik bonusu: tepedeki birlik %25 fazla vurur — `sim::ground`: zemin artık motorun `HeightField`'ı (simülasyon düzlemde, yükseklik yanında bir alan; görünüm onu çiziyor, imleç onda seçiyor), Düello haritasında iki ayna tepe (5 m), bina tabanını düzlüyor; vuran, vurduğundan en az 2 m yüksekteyse ×1,25 (darbe ve ok); `data/match.ron` `high_ground`; testler `sim::ground` (2026-12-06). *"Tepede"nin kaç metre olduğunu belge söylemiyor: 2 m (bir hücre) seçildi.*

### Tasarım (paralel)
- [x] `[TASARIM]` Arazi dokuları: çimen, toprak, kaya, kum, kar yok (3 harita için) — `tools/blender/ground.py` paletten 5 döşenebilir doku (çimen, kuru çimen, toprak, kaya, kum); `view::ground` motorun katmanlı zemininde kuralla boyuyor: kuru çimen lekeler ve yamaçlarda, kaya yalnız en dikte, toprak binaların altında, kum suyun 2,5 m yakınında; `docs/art/style-guide.md` "The ground" (2026-12-06). *Bilinen kusurlar orada.*
- [x] `[TASARIM]` Sis görünümü: siyah, gri, hayalet bina stili — keşfedilmemiş neredeyse siyah (taban 0,04), keşfedilmiş gri (105/255), kenar 3×3 iki kez bulanık; hayalet bina son görüldüğü gibi donuk ve soğuk, solgun bir tonda (`view::models::ghost`, renkler ×(0,6, 0,68, 0,9)), görülünce asıl rengine dönüyor (2026-12-06). *Kusur: gerçek renksizleştirme gölgelendirici ister, ton çarpımı hafif kalıyor — cila (7. faz).*

---

## Hafta 3–4: Bölgeler ve Egemenlik

- [x] `[OYUN]` Bölge sistemi: bölge sınırları, sancak noktası (8 m), değer (1 / 1,5 / 0,5) — `sim::region`: her hücre en yakın merkezin bölgesi (Voronoi, 2 m ızgara); 1v1 test haritalarında 7 bölge (2 başlangıç + 5 tarafsız, ayna simetrik, ortada bir zengin); değerler ve 8 m `data/match.ron`'da; sınırlar ve kesik sancak halkası `view::regions`'ta (2026-12-06). Yerler testin, harita üreticisine kadar.
- [x] `[OYUN]` Ele geçirme: 30 sn, ek askerle ×3'e kadar, Sancaktar ×2, çekişmeli durum, 10 sn'de geri dolma, köylü ve kuşatma alamaz — `sim::capture`: her asker bir sayılır (Sancaktar iki), hız en çok ×3; "her ek asker hızı artırır" bir askerlik hız olarak okundu; kurallar `data/match.ron`'da; halka sayacı gösteriyor; `capture_tests` ve `--test`'te "regions" (keşifçi emirle alıyor, rakibinki tarafsızlaştırıp geri alıyor) (2026-12-06)
- [x] `[OYUN]` Başlangıç bölgesi: Merkez ayaktayken alınamaz — bölgesinde sahibinin şehir merkezi duruyorsa sayaç aşınmıyor; test: `a_start_region_cannot_be_worn_while_its_town_center_stands` (2026-12-06)
- [x] `[OYUN]` EP akışı: bölge değeri × çağ çarpanı + harika +3/sn — `sim::sovereignty`: her adım tutulan bölgelerin değeri × çağ çarpanı + bitmiş harika başına 3; hedef, çarpanlar ve harika `data/match.ron`'da; test: Çağ III'te 4 bölge (başlangıç + 3) 6.000'e 19,05 dakikada — belgedeki "yaklaşık 19 dakika" (2026-12-06)
- [x] `[OYUN]` Bağlı bölge: yol/ray/deniz ile Merkez'e bağlıysa +%25 vergi ve +0,25 değer — *+0,25 değer (2026-12-06):* `region::link` her adımda sahibinin yol/ray ağı (raylar yol ağına katıldı) bölgeye uzanıyorsa ya da bölgede limanı varken evde (Merkez yanında veya yolla bağlı) bir limanı daha varsa bağlı sayıyor; Merkez'in kendi bölgesi sayılmıyor (belgedeki 19 dakika hesabı da öyle); `link_tests`. +%25 vergi `sim::tax`'ta.
- [x] `[OYUN]` Bölge vergisi 0,5 A/sn; Vergi Defteri, Bankacılık, Divan, Kutsal Sancak, Menzil Teşkilatı teknolojileri — `sim::tax` (başlangıç bölgesi de ödüyor: "elde tutulan her bölge"; bağlıya +%25); beş teknoloji `techs.ron`'da (Bankacılığın "+%25 daha"sı çarpan olarak okundu: ×1,25 × 1,25; süresi verilmeyenler çağının süresiyle), Bizans'ın vergiden %20'si; `tax_tests`. 15 dakikalık ekonomi: İmparatorluk 13:27 → 12:30 (`docs/measurements.md`) (2026-12-06). *Külliye'nin ve Tema Kalesi'nin kendi bölgesinde fazladan vergisi henüz yok (ulus dosyalarında not).*
- [ ] `[OYUN]` Deniz bölgeleri: şamandıra kulesi, yalnız savaş gemileri alır, boğaz kontrolü — *yapıldı (2026-12-06):* `RegionKind::Sea`, Kıyı haritasında iki deniz bölgesi (derin suda, değeri 1), sancağını yalnız savaş gemileri alıyor (`sea_by`), sahibinin balıkçıları içinde %25 hızlı (`region::fishing`); `sea_region_tests`. *Kalan: boğaz kontrolü (şamandıranın 8 m'deki ateşi) — boğazı olan harita şablonuyla (Hafta 5–6); şamandıranın modeli tasarım maddesi.*
- [x] `[OYUN]` İkmal kuralı (test edilecek): bağlantısız bölgede 90 sn sonra −%10 saldırı — `sim::supply`: ordu (saldırısı olan kara birimi, köylü değil) sahibinin bağlı ya da Merkez'li bölgesi dışında 90 sn kalınca %10 zayıf vuruyor ve onu bina iyileştirmiyor, Şifacı iyileştiriyor (bölüm 2: "Şifacı olmadan iyileşemez"); değerler `data/match.ron`'da; `supply_tests` (2026-12-06). *"Test edilecek": sahibin oyunuyla karar.*
- [x] `[OYUN]` Kazanma koşulları: Egemenlik (6.000), Fetih, Harika (5 dk) — `sim::victory`: Fetih = Merkez, Kale ve asker kalmadı (köylü asker değil); Egemenlik = hedefe ilk ulaşan; Harika = bitmiş harika 300 sn ayakta, bitince herkese bildirim; kurallar `data/match.ron`'da; sonuç ekranı nasıl kazanıldığını söylüyor; `victory_tests` (2026-12-06). *Maç ayarlarındaki aç/kapa: maç ayarları ekranıyla (Hafta 5–6).*
- [x] `[OYUN]` %75 uyarısı, Direniş bonusu, teslim olma — `sim::victory`: hedefin %75'inde herkese bir kez bildirim ve `Outcome::revealed` (Merkez 60 sn görünür: sis gelince okuyacak); Direniş: en fazla 1 bölgesi kalan, başkası daha fazlasını tutarken +%20 üretim hızı ("en fazla 1" başta herkese uymasın diye böyle okundu; test edilecek); teslim: `CommandKind::Surrender`, F10 sorar, Enter onaylar; değerler `data/match.ron`'da; `victory_tests` (2026-12-06). *Takım oyununda birimlerin takım arkadaşına geçmesi: takımlar gelince.*
- [x] `[OYUN]` Üstte Egemenlik çubuğu — `hud::sovereignty_bar`: şeridin altında ortada 520 px, her oyuncunun EP'si kendi renginde çizgi, %75'te uyarı çentiği; altında kendi EP'n, saniyelik kazanç ve ayaktaki harikanın kalan süresi (2026-12-06). *Son görünüm `[TASARIM]` Son HUD maddesiyle; alttaki yazı açık zeminde zayıf okunuyor.*

### Tasarım (paralel)
- [x] `[TASARIM]` Sancak noktası modeli ve sahibinin renginde ışık sütunu — `tools/blender/nodes.py` `flag_point` (basamaklı sekizgen taş kaide, demir bantlı direk, sahibinin renginde kırlangıç kuyruklu sancak, altın topuz); `view::flag_points`: tutulan noktada finialden yükselen, yukarı solan 24 m'lik katkılı ışık sütunu, el değiştirince yeniden boyanıyor; Merkez'in üstünde durduğu ev bölgesinde ikisi de çizilmiyor (2026-12-06). *Kusurlar style-guide'da.*
- [x] `[TASARIM]` Deniz şamandıra kulesi — `nodes.py` `buoy_tower`: sahibinin renginde kuşaklı sekizgen ahşap şamandıra, payandalı dört direkli kule, ateş sepetli platform (boğazın gözcü ateşi), kameraya dönük flama; deniz bölgesinin merkezinde gemiler gibi dalgada sallanıyor, tutulunca ışık sütunu (2026-12-06).
- [x] `[TASARIM]` Son HUD tasarımı: üst şerit, Egemenlik çubuğu, mini harita çerçevesi, seçim paneli, komut ızgarası — HUD v1 (`docs/art/ui.md`): üstten aydınlık ahşap paneller, pirinç kenar ve içinde koyu çizgi, gölge, köşelerde pirinç bağlantı parçası (`tools/ui/frame.py`); bilgi kutuları (ipucu, uyarı, ulus açıklaması) parşömen üstüne mürekkep; Noto Sans gövde, Noto Serif Bold başlık (çağ, seçilenin adı, maç sonu; OFL, `assets/fonts/`); şeritte çağ ve F1 ipucu sağda, dar pencerede akın süresi ve çağ şeridin altında levhada; Egemenlik yazısı çubuğun panelinde; seçim paneli mini harita ile ızgara arasına sığıyor; boş komut yuvası soluk oyuk, tuş harfi ve sayı koyu rozette (2026-12-06). *Kusurlar: ahşapta damar yok (dokuyu esnetecek dokuz dilim UI motorda yok, cila); yalnız 948 px pencerede görüldü; mobil düzen 06'da.*

---

## Hafta 5–6: Haritalar ve yapay zekâ temeli

- [x] `[OYUN]` Harita üretici: şablon + tohum, ayna simetri, kaynak yerleşimi — `sim::mapgen` (`data/maps.ron`): SplitMix64 tamsayı zarı, `sin` yok, aynı tohum her makinede aynı harita; 1v1/2v2'de yarım tur, 4 kişide çeyrek tur döndürme, kıyıda kuzey–güney ayna; tarafsız sancak noktaları (tek kalan ortada, merkeze en yakınlar zengin), deniz bölgeleri derin suda, tepeler, orman kümeleri, her tarafsız noktada av, zengin bölgede 3.000'lik maden; `--map plateau --size 2v2 --seed 42`; testler `mapgen_tests` (2026-12-06).
- [x] `[OYUN]` Anadolu Yaylası, Bozkır, Kıyı şablonları; 1v1 / 2v2 / 4 kişilik boyutlar — `data/maps.ron`: 160/220/260 m, 5/7/9 tarafsız bölge; yayla alçak tepeli ve ormanlı, bozkır düz, avı bol, ağacı az, kıyıda 2 deniz bölgesi. Kıyı 4 kişilikte deniz iki yanda (doğu ve aynası batı), harita iki eksende aynalı, her oyuncu kıyıya eşit uzaklıkta, her çeyrekte bir deniz bölgesi (sahibin kararı, 2026-12-06).
- [x] `[OYUN]` Maç ayarları ekranı: harita, boyut, ulus, EP hedefi, harika zaferi, başlangıç çağı, nüfus sınırı — `hud::match_setup` (ulus seçiminin yerini aldı, pencerenin ilk ekranı): harita (3 şablon + 3 test haritası), boyut, tohum, EP hedefi (3.000 / 6.000 / 9.000 / kapalı), harika zaferi, başlangıç çağı, nüfus sınırı (75 / 100 / 150 / 200 — belge değer vermiyor, seçildi), oyuncu başına ulus; her ayar tıklandıkça sıradakine geçen bir düğme. `sim::settings::MatchSettings` senaryonun parçası, durum özetinde; hedef ve sınır veriye yazılıyor (sıcak yeniden yüklemede de korunuyor), hedef kapalıyken puanla kazanan ve %75 uyarısı yok, harika kapalıyken harika sayılmıyor, sonraki çağda başlayan ulusun o çağa kadarki bonuslarını alıyor; `settings_tests`, `--test`'te "match settings" (2026-12-06). *Sanayi Çağı aç/kapa 07'de, Sanayi gelince; 2v2 takımlar gelene kadar (08) herkes kendi için.*
- [x] `[OYUN]` Yapay zekâ strateji katmanı (utility AI, saniyede 1): ekonomi, ordu, bölge, savunma, çağ, harika puanları — yeni katman `ai` (`sim`'i yalnız okur, komut kuyruğundan oynar): `ai::perception` hilesiz algı (kendi her şeyi; rakibin yalnız gördüğü ve bir süre hatırladığı askerleri; herkese söylenen çağlar, EP ve tarafsız bölgelerin sahipleri), 15 girdi 0–1; `ai::strategy` motorun `gizmo::ai` utility eylemleriyle altı önceliği puanlıyor (her biri `data/ai/strategy.ron`'daki eğrilerin çarpımı × kişiliğin eğilimi), yapılamayanı (son çağda çağ, harika çağı dışında / harika zaferi kapalıyken harika, tutulmamış bölge kalmayınca bölge) baştan eliyor, süregeleni `sticky` kadar tutuyor; dört kişilik (Fatih, Mimar, Akıncı, Muhafız), maç başına biri maçın başlangıç durumundan seçiliyor; izleyen dışındaki her oyuncu bilgisayar, her adımdan önce düşünüyor; `ai::tests` (2026-12-06). Belgeden: köylü hedefleri 20/35/50/50 ve saniyede bir; eğriler, üs yarıçapı, hafıza ve kişilik ağırlıkları seçildi, gece raporuyla ayarlanacak. *Seçilen öncelik henüz emre dönmüyor: plan katmanı (GOAP) sıradaki madde.*
- [ ] `[OYUN]` Plan katmanı (GOAP): hedef → bina, birlik, teknoloji sırası
- [ ] `[OYUN]` Açılış dosyaları: `data/ai/openings/` (4 ulus, ilk 5 dakika)
- [ ] `[OYUN]` Birim katmanı (behavior tree): hedef seçimi, geri çekilme, okçu mesafe koruma

### Tasarım (paralel)
- [ ] `[TASARIM]` 3 haritanın süs varlıkları (Higgsfield + Blender'da sadeleştirme): kaya kümeleri, çalılar, harabeler
- [ ] `[TASARIM]` Efektler: toz, yangın (%33 canda), vuruş, ölüm

---

## Hafta 7–8: Yapay zekâ derinliği ve test düzeni

- [ ] `[OYUN]` Ordu bileşimi: görülen düşmana karşılık tablosuyla üretim
- [ ] `[OYUN]` Lojistik yapay zekâsı: uzak madene Ambar + Kâğnı, Çağ III'te ray; rakip taşıyıcılara baskın
- [ ] `[OYUN]` Deniz yapay zekâsı: balık ekonomisi, deniz bölgeleri, çıkarma planı
- [ ] `[OYUN]` Orta zorluk ayarı (1,5 sn tepki, ×1,0 toplama, hilesiz)
- [ ] `[TEST]` Gece AI–AI betiği: 100 maç, `--test` modu ile
- [ ] `[TEST]` Rapor: ulus başına kazanma oranı, ortalama maç süresi, çağ geçiş dakikaları
- [ ] `[TEST]` Raporla ilk denge turu (RON'dan)
- [ ] `[TEST]` Yapay zekâya karşı 5 tam maç oyna, notları al

---

## Kapı — Dikey dilim kapısı (06'ya geçmeden önce)

- [ ] Yapay zekâya karşı başından sonuna 20–25 dakikalık tam maç oynanıyor
- [ ] Bu maçta tüm sistemler çalışıyor: ekonomi, lojistik, çağlar, uluslar, donanma, bölgeler, EP, sis, mini harita
- [ ] Üç kazanma koşulu da test edildi
- [ ] Gece AI–AI raporu üretiliyor; hiçbir ulus %40'ın altında veya %60'ın üstünde değil
- [ ] `[MOTOR #6]`, `#7`, `#8` motorda yayında, testleri geçiyor
- [ ] *04'ten ertelendi (sahip meşgul, 2026-12-06):* sahip her ulusla birer maç oynar (toplam 4), "her ulus farklı hissettiriyor mu?" notlarını yazar
- [ ] *04'ten ertelendi:* sahip Kıyı haritasında bir kara–deniz maçı oynar
- [ ] *03'ten, 04 üzerinden ertelendi:* sahip 15 dakikalık ekonomi oyununu kendi oynar, Çağ III'e ulaşır; Krallık Çağı'nın 8. dakikada gelmesi geç mi, karar verir (`docs/measurements.md`'deki denge denemeleri)
- [ ] Karar: proje devam mı? (Gerekirse bu noktada PC + web erken sürümü GitHub'da yayımlanabilir)
