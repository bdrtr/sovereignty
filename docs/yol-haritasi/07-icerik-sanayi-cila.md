# 07 — İçerik, Sanayi Çağı, cila

**Süre:** 12 hafta (20 Eyl 2027 – 12 Ara 2027)
**Amaç:** Sanayi Çağı, kalan haritalar, eğitim, zorluk seviyeleri, ses, dil ve açık beta.
**Önceki dosya:** `06-mobil-ve-web.md` · **Sonraki dosya:** `08-cok-oyunculu.md`

---

## Hafta 1–4: Sanayi Çağı

- [x] `[OYUN]` Çağ V geçişi: 1.500 Y, 1.200 A, 500 O; şart: Demir Ray + Topane + İstasyon; EP ×2,5
- [x] `[OYUN]` Maç ayarı: Sanayi Çağı açık/kapalı; açıkken EP hedefi 8.000. Belgenin "kapatılabilir" demesi varsayılanın açık olduğu diye okundu (`data/match.ron`, tek değer)
- [x] `[OYUN]` Binalar: Fabrika (en fazla 3, saniyede 1 kaynak), Telgraf Kulesi, Yıldız Tabya. Belgenin vermediği değerler veride not edildi (Fabrika'nın zemini, Tabya'nın atışı, zırhı, zemini, görüşü). Modelleri yok: yer tutucu çiziliyor, `[TASARIM]` maddesine kadar
- [x] `[OYUN]` Birlikler: Tüfekli Piyade, Ejderha Süvari, Sahra Topu, Buharlı Fırkateyn. Atış aralığı, gülle hızı, eğitim süresi ve gövde belgede yok: en yakın birlikten alındı, veride not edildi. Fırkateyn Buharlı Gemi'yi bekler
- [x] `[OYUN]` Buharlı Lokomotif: 400 kapasite, rayda 14 m/sn, sefer başına 5 Odun. Odun yüklenirken ana stoktan ödenir, yoksa kaynağında bekler; 100 m'lik hatta saniyede ~22 (belge ~23). Buhar Makinesi'ni bekler
- [x] `[OYUN]` Teknolojiler: Buhar Makinesi, Ateşli Silah Reformu, Seri Üretim, Telgraf Ağı, Çelik Döküm, Buharlı Gemi. Süreler belgede yok: 100 sn (askerî teknolojilerin 25/40/60/80'inin bir adım ötesi), veride not edildi
- [x] `[OYUN]` Ateşli Silah Reformu: Teberdar, Muhafız, Ağır Arbaletli → Tüfekli Piyade dönüşümü. Yalnız bu üçü: dördüncü birliğine yükseltilmemiş hat olduğu gibi kalır, sonra yükseltilince tüfekliye gider. Okçu Meydanı da Ağır Arbaletli'nin yerine Tüfekli eğitir
- [x] `[OYUN]` Ulusların Sanayi bonusları (Nizam-ı Cedid, Atlı Posta, Saray Atölyeleri, Erken Sanayi). Sanayi Çağı'na girilince geçerli olur. İngiltere'nin fırkateyni, savaş gemilerinin baştan +1'iyle birlikte +2 menzil alır
- [x] `[OYUN]` Yapay zekâya Sanayi Çağı kararları. Belge (bölüm 12) Sanayi için bir şey söylemiyor; seçilenler `data/ai/plan.ron`'da: Topane, İstasyon ve Demir Ray üzerinden Sanayi'ye geçer; merkezinin yanına üç fabrika kurar, her birini stokta paya göre en eksik kaynağa ayarlar; Seri Üretim, Çelik Döküm, Buhar Makinesi, Telgraf Ağı, Buharlı Gemi sırasıyla araştırır; kaybettiği vagonun yerine lokomotif eğitir; telgrafın bildirdiği düşmanı bilir. Ateşli Silah Reformu dışarıda (hatlarını dördüncü birliğe yükseltmez); Yıldız Tabya ve Telgraf Kulesi kurmaz
- [ ] `[TEST]` Sanayi açık maç süresi: hedef 28–32 dk — ölçüldü (2026-12-08, `docs/measurements.md`): 37,7 dk; yapay zekâ İmparatorluk'a ~28 dk'da varıyor, Sanayi'ye hiç ulaşmıyor. Denenen iki değişiklik (Çağ önceliğinin eğrilerini yumuşatmak: İmparatorluk ~20 dk, Sanayi'ye 200'de 3, ama maç 38,7 dk, 27 maç sonuçsuz ve tek başına bilgisayar 10 dk'da maden kampı kurmuyor; köylüyü öne almak: daha kötü) tutulmadı. Hedefe inmek EP hedefi (8.000) / bölge puanları (sahibin kararı) ya da yapay zekânın çağ hızı (hafta 5–7 zorluk ve kişilikler, 8–10 denge turu) ister — açık

### Tasarım (paralel)
- [x] `[TASARIM]` 4 ulusun Sanayi Çağı mimarisi (Bizans ve Moğol için "yaşasalardı nasıl olurdu" yorumu) — her ulusun altı ortak binasına `_industrial` model, hasarlı halleriyle (72 model): Osmanlı Tanzimat kasabası (saat kuleli hükümet konağı, cumbalı üç katlı konak, Selimiye benzeri kışla), yaşayan Bizans (üç katlı bantlı duvar, kubbe, saatli çan kulesi), yaşayan Moğol (1900 Urga'sı: tahta çitli *khashaa* avlusu, sobalı ger, gri kiremitli badanalı tuğla salon, telgraf direği), İngiltere (Gürcü/Viktorya tuğlası, revaklı ve saat kubbeli belediye binası, Cornwall maden makine dairesi); kamplar buhara geçer (buharlı hızar, buharlı değirmen, maden kulesi). Ortak parçalar `tools/blender/industrial.py`; görseller ve kusurları `style-guide.md`'de. Fabrika, Telgraf Kulesi, Yıldız Tabya ortak gri kutu kaldı; kampların bacaları tütmüyor
- [x] `[TASARIM]` Fabrika, Telgraf Kulesi, Yıldız Tabya — ortak gri kutu modeller (`blockout.py`), hasarlı halleriyle; görsel `docs/art/industrial-buildings.png`, kusurları `style-guide.md`'de. Fabrikanın camlı çatı yüzleri kameraya (güneye) dönük, kuzeye dönük olunca yukarıdan düz levha gibi görünüyordu
- [x] `[TASARIM]` 5 Sanayi birliği + animasyonları — ortak gri kutular, ortak iskelet ve kliplerle: Tüfekli (insan, okçu nişanı), Ejderha (atlı, atlı nişan), Sahra Topu (top), Lokomotif (koçbaşının iki aksı: tekerlekler döner, gövde düz), Buharlı Fırkateyn (kendi gemi iskeleti); görsel `docs/art/industrial-units.png`
- [x] `[TASARIM]` Baca dumanı ve lokomotif buharı (GPU parçacık / duman) — fabrika bacasından (bitmişse) ve Topane'nin iki bacasından (çalışırken) kömür dumanı, giderken lokomotiften buhar ve fırkateyn bacasından duman (`src/view/stacks.rs`). Motorda GPU parçacıklarının yerçekimi tek sayıydı, duman yükselemiyordu: `[MOTOR]` parçacık başına `gravity_scale` (Gizmo `f692fd17`); yangın dumanı da artık yükseliyor (çatıya geri düşüyordu). Görülen: Fabrika'nın görüşü yok (belgede değer yok, veride boş), yanında birlik yoksa kendi fabrikası karanlıkta kalıyor

---

## Hafta 5–7: Haritalar, eğitim, zorluk

- [x] `[OYUN]` Nehir Boyu haritası: 3 sığ geçit, köprü yerleri, nehirde gemiler — *2026-12-08:* `data/maps.ron`'da `river` şablonu ("Riverside"): nehir haritanın ortasından kuzeyden güneye akıyor, iki tarafın üsleri iki yakasında; harita yarım dönüşle kendi aynası (nehir hücresi hücresine iki yanda aynı). 16 m genişliğinde — köprünün 12 m açıklığından geniş —, dört köprü yerinde 8 m'ye daralıyor, yani köprü yalnız oralara kuruluyor. Üç geçit (ortada ve yarı genişliğin 0,6'sında kuzeyde ve güneyde, 10 m), her biri zengin bölge, bayrak noktası geçidin üstünde, yanında altın madeni (ortadakinin iki yakasında birer). Nehir sığ su: Balıkçı, Nakliye ve Kadırga gider, Kalyon gitmez; Liman ve Tersane kıyısına yarı suda kurulur. Kıvrımı ve genişliği tohumdan (4–8 m, 70–110 m). Ölçüler seçildi. 1v1 ve 2v2'de var; 4 kişilik (herkes kendine) haritası yok — ikiye bölen nehrin iki tarafı yok (seçildi); maç ayarları o boyutu atlıyor. Gece raporu artık dört şablonu sırayla oynuyor; 12 maçlık deneme: nehirde 3 maç da Egemenlik'le bitti (39–42 dk). Test: `a_river_parts_the_map_and_is_crossed_at_its_fords`. *Görsel set (köprü yerlerini gösteren işaretler, sazlık) aşağıdaki `[TASARIM]` maddesinde.*
- [x] `[OYUN]` Takımada haritası: her oyuncu kendi adasında — *2026-12-08:* `data/maps.ron`'da `archipelago` şablonu ("Archipelago"): bütün harita deniz, her üssün çevresinde 40 m'lik bir ada, her tarafsız bayrak noktası 15 m'lik kendi adacığında; adacıklar üs adalarından en az 10 m su ile ayrı, yani hiçbir tarafsız bölgeye yürüyerek gidilmiyor — Nakliye gerekiyor. 6 m sığlık, ötesi derin su; deniz bölgeleri derin suda (1v1'de 2, 4 kişilikte 4). Balıklar haritayla geliyor: her üssün adasının sığlığında `match.ron`'daki kadar, derin sularda sürüler. Kıyılar dalgalı; her ada kendi yönü ve tohumdan fazıyla, kopyası yönüyle döndüğü için harita hücresine kadar simetrik. Görünüm: kum, sığlık ve derin su, kıyıya uzaklık alanından kesilmiş üçgenlerle (`view::water::field`). Ölçüler seçildi. Üç boyutta da var. Test: `on_an_archipelago_every_base_has_its_island_and_the_rest_is_reached_by_sea`. *Bilgisayarın çıkarma planı 05'teki deniz yapay zekâsı maddesinde (2026-12-08): gece denemesinde takımadanın 5 maçı da Egemenlik'le bitti (33–39 dk).*
- [ ] `[OYUN]` Eğitim görevi, 6 bölüm: toplama, inşa, ordu, çağ atlama, bölge alma, lojistik
- [x] `[OYUN]` Zorluk seviyeleri: Kolay, Zor, Sultan — *2026-12-08:* `data/difficulty.ron`'da dört seviye, belgenin tablosundan: Kolay 3 sn ×0,8, Orta 1,5 sn ×1,0, Zor 0,5 sn ×1,0, Sultan 0,25 sn ×1,2; davranışları da veride (`holds_off`, `counters`, `raids`, `hunts`, `fronts`). Kolay ilk 10 dakika savaşa gitmiyor, baskın yapmıyor, rakibin tuttuğu bölgeye yönelmiyor (tarafsızları alıyor, kendini savunuyor); karşılık seçmiyor: her bina eğitebildiklerinden orduda en az olanı eğitiyor (karma ordu), karşılık binası kurmuyor. Zor ve Sultan'ın baskıncıları taşıyıcıdan sonra, rakibin bildiği Merkez'lerinden uzakta görülen köylüleri de avlıyor (algı onları ayrıca hatırlıyor); ordu iki cephede savaşa gidiyor: en yakın bilinen rakip binası ve ondan en az 40 m uzaktaki sonraki, cephe başına en az dört asker, her cephe askerlerin ona en yakın payını alıyor (`data/ai/plan.ron`'da `fronts`; belge "çoklu" diyor, iki seçildi). Lojistik baskını Bölüm 12'nin "Lojistik ve deniz" kısmından her bilgisayarın işi ve Orta'da 05'ten beri var; Kolay'da yok (seçildi). Maç ayarlarında "Difficulty" düğmesi (kolaydan zora sırayla, Orta varsayılan); 1'den farklı toplama çarpanı adının yanında yazıyor: "Sultan (gathers ×1.2)" — belgenin "oyuncuya açıkça bildirilir"i. Panel 9 ayara göre uzadı; telefon düzeni de sığıyor (bakıldı). `--night` artık `--difficulty` alıyor: Kolay ve Sultan'da 10'ar maç hatasız, hepsi sonuçlandı (Sultan'da biri 45 dakikada sonuçsuz); 0,25 sn tepkiyle 10 maç 117 sn (Kolay 99 sn). `--test` maç ayarlarında zorluğu bir adım (Zor'a) tıklayıp maçın o seviyede başladığını doğruluyor. Testler: `the_difficulty_levels_are_the_documents_four_easiest_first_each_with_its_behaviour`, `easy_makes_no_raid_medium_raids_a_cart_and_hard_hunts_a_villager_seen_away_from_its_town_center`, `easy_trains_a_mixed_army_and_answers_no_one`, `hard_goes_to_war_on_two_fronts_far_enough_apart_with_soldiers_enough_for_each`, `the_difficulty_goes_round_the_four_levels_from_medium_and_says_a_gathering_advantage`. *Her seviyenin oynanışta nasıl hissettirdiği sahibin oyunuyla (kapıdaki "dört zorluk oynanıyor").*
- [ ] `[OYUN]` Yapay zekâ kişilikleri: Fatih, Mimar, Akıncı, Muhafız
- [x] `[MOTOR #9]` Komut kaydı ve tekrar (replay) API'si — *2026-12-08:* Gizmo `932824c3`, `gizmo_core::replay`: `Replay` (oyunun başlığı, her komut uygulandığı adımla, her N adımda oyunun durum özeti), `Recorder` (komutları ve kontrol noktalarını kaydeder; geri giden adımı reddeder), `Playback` (her adımın komutlarını verir, kontrol noktasını karşılaştırır; farklı oynayan tekrar `Divergence` ile nerede ayrıldığını söyler), RON olarak satır başına bir komut; başka sürüm kapsayıcı reddediliyor. Hız oyunun saatinin işi, API'nin değil. Demo `tekrar`: on iki pul bir dakika otomatik pilotla kaydediliyor, ×1/×2/×4 izleniyor; `--test` her hızda 60 kontrol noktasını, kare sayısını ve bir santim kaydırılmış ya da düşürülmüş emrin ilk kontrol noktasında yakalandığını doğruluyor. Motorun `STATUS.md` ve `CAPABILITY_GAPS.md` §C16bj'si yazıldı. Yapılmayan: platformlar arası tekrar (belgede sonraki iş), geri sarma, sıkıştırma
- [x] `[OYUN]` Maç tekrarını kaydet ve izle; hız ayarı (×1, ×2, ×4) — *2026-12-08:* `sim::replay`: her maç komutlarıyla kaydediliyor (adımın kendisi alıyor, kim oynarsa oynasın aynı); başlıkta senaryonun tamamı (harita, oyuncular, ayarlar), izleyen oyuncu, oyun sürümü ve denge verisinin parmak izi; her 5 saniyede durum özeti. Maç kazananla bitince pencere tekrarı oyuncunun klasörüne yazıyor (Linux'ta `~/.local/share/sovereignty/replays/2026-12-08-1430-plateau.ron`) ve maç sonu afişi nereye yazıldığını söylüyor; `sovereignty --replay <dosya>` izliyor. İzlerken kuyruk yalnız tekrarın komutlarını alıyor (oyuncunun emri alınmıyor, seçim yalnız bakmak için), bilgisayar oyuncuları düşünmüyor (emirleri tekrarda), komut ızgarasının yerinde tekrar paneli: geçen süre / toplam, ×1 ×2 ×4, Duraklat (Space); farklı oynayan tekrar ayrıldığı yerde duruyor ve "kayıttan farklı oynuyor" diyor. Maç ortasında veri dosyası yeniden yüklenirse kayıt bırakılıyor (komut dışı değişiklik), izlerken yeniden yükleme uygulanmıyor. Gece koşusu `--replays` ile her maçın tekrarını yazıyor (yapay zekâ maçlarını izleyip incelemek için: 12 dakikalık iki bilgisayarlı maç ~27 kB). `--test`'e "replay" kontrolü: bilgisayara karşı 3 dakika, oyuncu teslim oluyor, tekrar dosyaya yazılıp geri okunuyor, ×4'te dörtte bir karede izleniyor, sonuç ve durum özeti aynı, izleyenin emri alınmıyor. Testler: `a_match_watched_again_is_the_same_match_to_the_last_bit_whatever_the_watcher_presses`, `a_replay_changed_by_one_order_stops_at_the_first_checkpoint_after_it`, `a_replay_kept_as_text_is_read_back_the_same`, `a_data_file_reloaded_mid_match_gives_the_recording_up`, `a_night_match_watched_again_without_its_computer_players_plays_the_same`, `a_replay_is_named_by_when_it_ended_and_its_map`. Tarayıcı ve telefon tekrar yazmıyor (oyuncunun klasörü yok); tekrar listesi ve pencereden açma ana menüyle (hafta 8–10). Yarıda kapatılan maçın tekrarı tutulmuyor

### Tasarım (paralel)
- [ ] `[TASARIM]` Nehir Boyu ve Takımada görsel setleri
- [ ] `[TASARIM]` Eğitim için vurgu oku ve ipucu kutusu görselleri

---

## Hafta 8–10: Ses, dil ve cila

- [ ] `[OYUN]` Ses kanalları: music, sfx, ui, voice; 3B savaş sesleri
- [x] `[OYUN]` "Üssüne saldırı var" uyarısı ve kenar oku — *2026-12-08:* `hud/attack.rs`: ekran dışında başlayan yeni bir saldırı (06'dan beri `view/alerts.rs` izliyor: bir çatışma bir uyarı) egemenlik çubuğunun altında 4 saniye söyleniyor — oyuncunun bir Merkez'inin ana yarıçapı içindeyse "Your base is under attack!", başka yerdeyse "You are under attack!" (kırmızı kenarlı panel). Çatışma sürdükçe (son darbeden 10 sn) ve ekran dışında kaldıkça ekranın kenarında ona dönük kırmızı bir ok duruyor (56 px, dokunmatikte 72); tıklayınca ya da dokununca kamera oraya gidiyor (hızlı düğmelerdeki Son uyarı gibi); savaş ekrana gelince ok kalkıyor. Ok üst panellerin ve uyarının yerinin altında kalıyor. Belgenin mini harita maddesindeki "saldırı uyarı noktaları" da burada: mini harita çatışmayı atan kırmızı bir halkayla gösteriyor. Okun çizimi `tools/ui/alert_arrow.py` (`assets/ui/frame/alert_arrow.svg`, `docs/art/alert-arrow.png`); bir tekrarı ×4'te izlerken pencerede bakıldı. `--test`'e "attack alert" kontrolü: kamera rakibin yarısına bakarken oyuncunun Merkezi hasar alıyor; uyarı söyleniyor, ok çıkıyor, oka tıklanınca kamera savaşa gidiyor ve ok kalkıyor. Testler: `the_arrow_stands_on_the_edge_toward_the_fight_and_points_at_it`, `an_attack_is_ringed_in_red_while_the_fight_goes_on`, `one_fight_is_one_alert_until_it_moves_or_goes_quiet`. *Sesi ses kanallarıyla (yukarıdaki madde); Türkçesi dil maddesiyle.*
- [ ] `[OYUN]` Dil: Türkçe ve İngilizce (`Locale`, `LocalizedText`)
- [ ] `[OYUN]` Ayarlar menüsü: ses, grafik kalitesi, dil, kontroller
- [ ] `[OYUN]` Ana menü, maç sonu istatistik ekranı
- [ ] `[TEST]` Gece AI–AI raporuyla denge turu: her ulus %45–55
- [ ] `[TEST]` Hata ayıklama: açık hata listesi sıfıra yakın

### Tasarım (paralel)
- [ ] `[TASARIM]` Müzik: her ulus için başlangıç, savaş, zafer, yenilgi temaları (+ Sanayi orkestral hali)
- [ ] `[TASARIM]` Birlik sesleri: ulus dilinde, birlik başına 3–4 cümle
- [ ] `[TASARIM]` Arayüz sesleri
- [ ] `[TASARIM]` Son simge seti

---

## Hafta 11–12: Beta yayını

- [ ] `[TASARIM]` Google Play mağaza görselleri ve GitHub sayfası görselleri
- [ ] `[TASARIM]` Tanıtım sahneleri: gemi batışı, sur yıkımı, lokomotif, büyük savaş (motorun vitrini)
- [ ] `[YAYIN]` GitHub Releases: Windows, Linux, macOS derlemeleri
- [ ] `[YAYIN]` VPS'te web beta
- [ ] `[YAYIN]` Google Play kapalı test kanalı
- [ ] `[YAYIN]` Hata bildirme yolu: GitHub Issues şablonu
- [ ] `[TEST]` Beta oyuncularından geri bildirim topla; her kültürden oyuncunun tasvir hakkındaki görüşü

---

## Kapı — Beta kapısı (08'e geçmeden önce)

- [ ] Beş çağ, dört ulus, beş harita, eğitim ve dört zorluk oynanıyor
- [ ] Ses ve TR/EN dil desteği tamam
- [ ] GitHub'da PC sürümleri, VPS'te web beta, Google Play'de kapalı test yayında
- [ ] Beta geri bildirimlerinden en kritik 10 madde çözüldü
- [ ] `[MOTOR #9]` motorda yayında, testleri geçiyor — *2026-12-08:* motorda commit'lendi ve testleri geçiyor (`932824c3`); push sahibin
- [ ] *06'dan ertelendi (sahip geçti, 2026-12-08):* orta seviye Android telefonda 30 fps ile tam maç oynandı; 400 birim ölçümü (`tools/android-bench.sh 400`), simülasyon adımı ≤ 8 ms, 25 dakikada ısınma ve pil. Ölçüm üçgenleri pahalı gösterirse LOD geçişleri (`_lod1`'ler hazır; birimler için motorun toplu çizimine LOD gerekir)
- [ ] *06'dan ertelendi:* dokunmatik kontrollerle tam maç oynandı (sadece telefonla, fare olmadan)
- [ ] *06'dan ertelendi:* web sürümü VPS'te açılıyor (`tools/web-nginx.conf`), Chrome, Firefox ve Safari'de tam maç oynandı
- [ ] *06'dan ertelendi:* Google Play geliştirici hesabı, iç test kanalına APK yüklendi
- [ ] *05'ten, 06 üzerinden ertelendi:* sahip yapay zekâya karşı 5 tam maç oynar, notlarını yazar
- [ ] *05'ten, 06 üzerinden ertelendi:* yapay zekâya karşı başından sonuna 20–25 dakikalık tam maç oynanıyor; bu maçta tüm sistemler çalışıyor (ekonomi, lojistik, çağlar, uluslar, donanma, bölgeler, EP, sis, mini harita)
- [ ] *04'ten, 05 ve 06 üzerinden ertelendi:* sahip her ulusla birer maç oynar (toplam 4), "her ulus farklı hissettiriyor mu?" notlarını yazar
- [ ] *04'ten, 05 ve 06 üzerinden ertelendi:* sahip Kıyı haritasında bir kara–deniz maçı oynar
- [ ] *03'ten, 04, 05 ve 06 üzerinden ertelendi:* sahip 15 dakikalık ekonomi oyununu kendi oynar, Çağ III'e ulaşır; Krallık Çağı'nın 8. dakikada gelmesi geç mi, karar verir (`docs/measurements.md`)
