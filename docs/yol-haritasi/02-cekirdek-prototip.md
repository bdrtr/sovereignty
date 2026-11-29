# 02 — Çekirdek prototip

**Süre:** 6 hafta (21 Ara 2026 – 31 Oca 2027)
**Amaç:** Toplama, inşa, üretim ve savaşın olduğu, 10 dakika oynanabilen ilk sürüm. Asıl soru: oyun eğlenceli mi?
**Önceki dosya:** `01-hazirlik.md` · **Sonraki dosya:** `03-ekonomi-caglar-lojistik.md`

---

## Hafta 1–2: RTS altyapısı motora

- [x] `[MOTOR #1]` `gizmo-rts`: seçim — tıklama, kutuyla seçim, çift tıkla aynı türü seçme (`komutan`daki koddan taşı)
- [x] `[MOTOR #1]` `gizmo-rts`: `Selected` bileşeni, oyuncu renginde seçim halkası — `Selected` bileşeni yerine tek kaynak olarak `Selection` kaynağı (iki kayıt birbirinden kopmasın diye); halka rengi `RingColour`
- [x] `[MOTOR #1]` `gizmo-rts`: birimin üstünde can çubuğu — `HealthBar`
- [x] `[MOTOR #1]` `gizmo-rts`: komut API'si — Yürü, Saldır, Topla, İnşa et, Dur; Shift ile sıralı emir — motor niyeti verir (`Smart` / `Command(id)` / `Stop`, Shift = sıralı), Yürü/Saldır/Topla/İnşa'ya oyunun `control` modülü çevirir
- [x] `[MOTOR #1]` `gizmo-rts`: bina hayaleti ve 2 m yerleşim ızgarası; geçerli yer yeşil, geçersiz kırmızı
- [x] `[MOTOR #1]` `gizmo-rts`: kontrol grupları (Ctrl+1–9)
- [x] `[MOTOR #1]` `komutan` demosunu `gizmo-rts` üzerine taşı; `--test` modu geçiyor — `--test` artık fareyle kutu çizip sağ tıkla emir veriyor
- [x] `[MOTOR #2]` Oyun verisi (RON) için sıcak yeniden yükleme: dosya değişince kaynak yeniden kurulur, olay yayınlanır — `gizmo::app::hot_data::HotData<T>`, demo `canli_veri`
- [x] `[MOTOR #2]` Hatalı RON'da oyun çökmez, son geçerli veri kalır ve ekrana hata yazar — Sovereignty'de hata ekranın sol üstünde
- [x] `[MOTOR]` `STATUS.md` ve `CAPABILITY_GAPS.md` güncellendi
- [x] `[OYUN]` Sovereignty'yi `gizmo-rts`'e geçir — `control` modülü, `--test`'te gerçek girdili sınama

### Tasarım (paralel)
- [x] `[TASARIM]` Gri kutu (geçici) modeller: Köylü, Milis, Okçu, Hafif Süvari — `assets/models/blockout/`
- [x] `[TASARIM]` Gri kutu binalar: Merkez, Ev, Kışla, Kereste Kampı — Kışla 8×8, Kereste Kampı 6×6 m (dokümanda yoktu, belirlendi)
- [x] `[TASARIM]` Kaynak düğümleri: ağaç, meyve çalısı, av hayvanı (geçici) — ağaç, meyve çalısı, geyik

---

## Hafta 3–4: Ekonomi çekirdeği

- [x] `[OYUN]` `ResourceNode`: tür, kalan miktar; tükenince kaybolur — `sim::SimResource`, türleri `data/resources.ron`; çalı ve ağaç yol ve yerleşim ızgarasında yer kaplar, tükenince açılır
- [x] `[OYUN]` `Gatherer`: köylü 10 birim taşır, en yakın bırakma binasına götürür — `sim::gather`; taşıma `units.ron` `carry`, bırakma `buildings.ron` `accepts`
- [x] `[OYUN]` Odun ve Yiyecek (av + çalı) toplama; dokümandaki hızlarla — hızlar mikro-birimde tam sayı (0,45/sn = adım başına 22 500); av şimdilik avlanmadan, düğüm gibi toplanıyor (avlama savaşla gelir)
- [x] `[OYUN]` Otomatik köylü: işi biten 8 m içindeki aynı türe geçer — yoksa bırakma binasına en yakın aynı türe; `--test`'in beşinci sınaması (ekonomi)
- [x] `[OYUN]` Boşta köylü sayacı ve `.` tuşu — sayaç HUD'da; `.` sıradaki boştaki köylüyü seçip kamerayı ona çevirir (motora `period` tuş adı eklendi)
- [x] `[OYUN]` İnşaat: `Construction`, birden fazla köylü hızlandırır (×1,7 / ×2,8), yarım bina %10 canla başlar — n köylü n^0,75 kat hızlı (2 → ×1,68, 4 → ×2,83; `match.ron` `build_speedup`), temel `foundation_hp` ile başlar; `--test`'in altıncı sınaması (inşaat)
- [x] `[OYUN]` Binalar: Merkez, Ev, Kışla, Kereste Kampı — Merkez köylü üretir ve her kaynağı alır, Ev nüfus verir, Kışla milis üretir, Kereste Kampı odun alır; Ev/Kışla/Kamp H/B/L ile yerleştirilir (Merkez'in kısayolu komut ızgarasıyla gelecek)
- [x] `[OYUN]` Üretim kuyruğu (en fazla 5), toplanma noktası, "tekrar" modu (kaynak oldukça üretmeye devam) — `sim::production`; Q / Shift+Q ×5 / R, bina seçiliyken sağ tık toplanma noktası (kaynağa konursa köylüler toplamaya başlar); üretim süreleri belgede yoktu: köylü 25 s, milis 21 s belirlendi; `--test`'in yedinci sınaması
- [x] `[OYUN]` Nüfus: Merkez +10, Ev +5, sınır 150 — sınırda üretilen birim kapıda bekler ("needs a house")
- [x] `[OYUN]` Başlangıç: 200 Y, 200 O, 100 A, 1 Merkez, 4 köylü, 1 izci — `data/match.ron`; çalı, orman ve geyik her üssün çevresine aynı düzende, merkeze dönük

### Tasarım (paralel)
- [x] `[TASARIM]` Arayüz tel kafes çizimi: üst şerit, mini harita yeri, seçim paneli, 3×4 komut ızgarası — `docs/art/ui.md`, PC ve yatay telefon (`tools/ui/wireframe.py`); açık soru: ızgara tuşları WASD kamerayla çakışıyor
- [x] `[TASARIM]` Simge seti v0 (~30 simge): kaynaklar, 4 bina, 4 birlik, temel komutlar — 32 simge, 64 ve 128 px, `assets/ui/icons/` (`docs/art/icons.md`)
- [x] `[TASARIM]` Köylü animasyonları v0: yürüme, odun kesme, toplama, inşa — ve bekleme; ortak iskelette (`tools/blender/animations.py`), `villager.glb` içinde

---

## Hafta 5–6: Savaş ve ilk oynanış

- [x] `[OYUN]` `Attack` ve `Armor` bileşenleri; hasar = en az 1, (saldırı + bonus − zırh) — `sim::combat`; saldırı ve zırh veriden, birimde `Combat` ve `Health`
- [x] `[OYUN]` Yakın saldırı ve mermili saldırı (ok); bekleme süresi — 2 sn, ok 25 m/sn (belgede yoktu, belirlendi ve belgeye yazıldı)
- [x] `[OYUN]` Ölüm, ceset 5 sn sonra kaybolur — simülasyon ölüyü hemen kaldırır, ceset görünümündür
- [x] `[OYUN]` Milis, Okçu, Hafif Süvari; karşılık bonusları (Milis süvariye +12, Okçu piyadeye +3, Hafif Süvari okçuya +6) — `--test`'in sekizinci sınaması (savaş): mızrakçılar süvari dalgasını yener
- [x] `[OYUN]` Davranış modları: Saldırgan (gördüğüne saldırır), Savunmacı (varsayılan; 12 m kovala, dön), Yerinde dur, Pasif — ızgaranın üçüncü sırası V B N M; vurulan birlik saldırana döner
- [x] `[OYUN]` Birim ayrışması ve grup yürüyüşü (`NavAgent::with_separation`) — motorda `steering_force` artık gerçek ivme sınırı (birimler 0,2 sn'de tam hıza çıkar), ayrışma hızlara harmanlanır
- [x] `[OYUN]` HUD v0: kaynak şeridi, nüfus, seçim paneli, komut ızgarası — `src/hud/`; ızgara tuşlarla ve tıklamayla aynı tanımdan (`control::grid`); mini harita faz 4'te
- [x] `[OYUN]` Basit rakip: 3., 6. ve 9. dakikada betikli saldırı dalgaları (yapay zekâ değil) — `match.ron` `waves`; içerikleri oynanarak ayarlanacak
- [x] `[OYUN]` Kazanma/kaybetme: Merkez yıkılırsa kaybedersin — `sim::victory`
- [x] `[OYUN]` `--test`: 10 dakikalık otomatik maç koşar, sonucu yazar — dokuzuncu sınama: betikli birinci oyuncu (`selftest/autopilot.rs`) üç dalgaya karşı ayakta kalır; sonuç satırı yazılır
- [x] `[TEST]` 150 birimde kare hızını ölç ve not al — `--bench`: 151 birimde ortalama 128 fps, kare 7,8 ms (95. yüzdelik 15 ms); `docs/perf.md`

### Tasarım (paralel)
- [x] `[TASARIM]` Birlik animasyonları v0: bekleme, yürüme, saldırı, ölüm — milis, okçu, hafif süvari (at ve binici tek iskelette, `rig_mounted`); köylüye ölüm; `docs/art/*-animations.png`, motorda `preview --clip` ile bakıldı
- [x] `[TASARIM]` Basit efektler: ok izi, vuruş kıvılcımı — `view/effects.rs`: can düşünce birimde turuncu kıvılcım, binada toz; okun ardında kısa iz; ölü yan yatar

---

## Kapı — Prototip kapısı (03'e geçmeden önce)

- [x] 10 dakikalık maç baştan sona oynanıyor: topla → inşa et → üret → savaş — betikli oyuncu her `--test`'te oynuyor; maç sonu ekranda (Zafer/Yenilgi), akın geri sayımı üstte, F1'de tuşlar; elle oynanış dış oyuncu testinde görülecek
- [ ] 3 dış oyuncuya oynatıldı; her birinden not alındı — nasıl yapılacağı ve not şablonu `docs/playtest.md`; oyuncuya verilecek kopya `tools/package.sh`
- [ ] Notlar okundu ve karar verildi: **eğlenceli mi?**
  - Evet → 03'e geç
  - Hayır → en büyük 3 sorunu bu dosyanın sonuna yaz, çöz, tekrar oynat
- [x] `[MOTOR #1]` ve `[MOTOR #2]` motorda yayında, testleri geçiyor — Gizmo `main`'de, CI yeşil
- [x] Dengede bir değer RON'dan, oyun kapatılmadan değiştirildi ve çalıştı — `--test`'in dördüncü sınaması (köylü hızı 2,2 → 4,4)
