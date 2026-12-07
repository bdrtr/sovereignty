# 06 — Mobil ve web

**Süre:** 6 hafta (9 Ağu 2027 – 19 Eyl 2027)
**Amaç:** Aynı oyun Android'de (Google Play) ve tarayıcıda (kendi VPS'inde) akıcı oynansın.
**Önceki dosya:** `05-egemenlik-sis-yapay-zeka.md` · **Sonraki dosya:** `07-icerik-sanayi-cila.md`

---

## Hafta 1–2: Android derlemesi ve dokunmatik kontroller

- [x] `[OYUN]` Android derlemesi (`demo-android` ve `scripts/android-apk.sh` kalıbıyla), `aarch64` — 2026-12-07: `tools/android-apk.sh`, `android/` crate'i; veri ve varlıklar APK'nin içinde iki paket (`data.pak`, `assets.pak`; APK 28 MB). API 35 emülatöründe açıldı, maç oynandı.
- [x] `[OYUN]` Arka plana alınıp geri gelince yüzeyin yeniden kurulması test edildi — 2026-12-07, emülatörde: aynı süreç, maç kaldığı yerden sürdü. Gerçek telefonda kapıdaki 30 fps maçında yeniden bakılacak.
- [x] `[OYUN]` Dokunmatik kontroller (2026-12-08: hepsi yerinde; telefonda bir maçta bakılacaklar kapıda):
  - [x] Dokun = seç, çift dokun = aynı türü seç — 2026-12-07: `gizmo::rts` dokunma kuralları (`TouchGestures`, `RtsTouch`); telefonda köylü seçildi
  - [x] Tek parmak sürükle = kamera kaydır — 2026-12-07: zemin parmağı izliyor (telefonda denendi); arayüzde başlayan sürükleme kaydırmaz
  - [x] Basılı tut (0,3 sn) + sürükle = kutuyla seçim — 2026-12-07: `--test` "touch controls" (telefonda bir daha bakılacak)
  - [x] İki parmak kıstır = yakınlaş/uzaklaş — 2026-12-07: `--test` "touch controls"; iki parmak sürükleyince de kaydırır
  - [x] Seçiliyken hedefe dokun = yürü / saldır / topla — 2026-12-07: birlik seçiliyken kendi birliği dışındaki her şeye dokunmak emir verir
  - [x] Bina yerleştirme: hayaleti sürükle, onay düğmesi — 2026-12-07: hayalet parmağın bıraktığı yerde durur; "Build here" / "Cancel" (`--test`'te ev kuruldu)
  - [x] Yol/ray çizme: parmakla çiz, onayla — 2026-12-07: sürükleyerek çizilir, "Lay it" ile döşenir (motor testinde; oyunda telefonda bakılacak)
  - [x] Hat atama: "Hat" düğmesi + iki depoya dokunma — 2026-12-07: arabalar seçiliyken "Haul line" (R), önce yükleme sonra boşaltma deposu; fareyle de çalışır (`--test` "rail line" iki istasyona dokunarak hat verir)
- [x] `[OYUN]` Sağ kenarda hızlı düğmeler: Tüm ordu, Boşta köylü, Ana üs, Son uyarı, Lojistik görünümü — 2026-12-07: komut ızgarasının üstünde bir sıra (`hud/quick.rs`); "son uyarı" için oyuncunun saldırıya uğradığı yer artık izleniyor (`view/alerts.rs`); `--test`: combat ve touch controls. Uyarı simgesi şimdilik çapraz kılıçlar
- [x] `[OYUN]` `DisplayScale` ve `SafeArea` ile HUD yerleşimi — 2026-12-08: paneller güvenli alanda (`SafeAreaRoot`), dokunmatikte ölçek 0,75'in altına inmez; boş komut ızgarası katlanır; maç ayarlarının sıkı düzeni. Telefonsuz bakmak için `phone_shot` (`docs/art/ui.md`)
- [ ] `[YAYIN]` Google Play geliştirici hesabı, uygulama kaydı, iç test kanalı — *sahip geçti (2026-12-08), 07'ye ertelendi.*

### Tasarım (paralel)
- [x] `[TASARIM]` Mobil HUD düzeni: dokunma hedefleri en az 48 dp — 2026-12-08: parmağın bastığı her düğme dokunmatikte 64 px = 48 dp (`docs/art/ui.md`, "HUD v1 on a phone"); F1/F10'un telefonda karşılığı yok, 07'nin duraklatma menüsüne
- [x] `[TASARIM]` Simgelerin küçük ekranda okunurluk testi; gerekirse sadeleştir — 2026-12-08: `tools/ui/phone_icons.py` ile 78 px ve yarısında bakıldı; ince ve koyu simgeler çıplak mürekkepte kayboluyordu, simgeyi gösteren düğmenin ortası artık aydınlık (`docs/art/icons.md`, "On a phone"). Simgeler yeniden çizilmedi

---

## Hafta 3–4: Performans

- [x] `[OYUN]` Mobil ve web'de nüfus sınırı 100 — 2026-12-08: `data/match.ron` `settings.mobile_pop_cap`; Android'de ve tarayıcıda maç ayarları 100'ün üstünü sunmaz, varsayılan 100
- [ ] `[OYUN]` LOD geçişleri: birlik ve binalarda uzak modeller — 2026-12-08 ölçüm: asıl modeller zaten LOD bütçesinde (birlik ortalama 208 üçgen, bina 607; 400 birim ≈ 83 bin üçgen), oyun `_lod1`'leri henüz yüklemiyor. Telefondaki 400 birimlik ölçüm üçgenlerin pahalı olduğunu gösterirse yapılacak. 2026-12-08 ikinci ölçüm: `_lod1`'ler üçgeni %61 azaltıyor (köylü 216 → 83, kasaba merkezi 1296 → 469), ama 400 birimlik sahne zaten ~80 bin üçgen; strateji kamerasında görünen her şey aşağı yukarı aynı uzaklıkta, mesafe LOD'u yakınlaşınca hepsini birden değiştirir; birimlerin toplu çiziminde (`CrowdAnimation`) LOD yok, bu bir motor işi. "Önce ölç" kuralıyla telefon ölçümüne bağlandı — *07'ye ertelendi.*
- [x] `[OYUN]` Web/Android sade render yolunda blob gölge ve seçim halkası — 2026-12-08: blob gölgeye gerek kalmadı, motorun sade yolu güneşin gölgesini (tek kademe) çiziyor; seçim halkası `gizmo::rts`'in torus mesh'i, her yolda çiziliyor. Tarayıcıda bakıldı (`docs/art/ui.md`, "In the browser"). Telefondaki ölçüm gölgeyi kapattırırsa blob gölge o zaman
- [ ] `[TEST]` Orta seviye bir Android telefonda 400 birim: hedef 30 fps — *sahip geçti (2026-12-08), 07'ye ertelendi.*
- [ ] `[TEST]` Profil: simülasyon adımı ≤ 8 ms — 2026-12-08, masaüstü: 400 birimde 8,0 → 2,2 ms (savaşın sayıları tür ve oyuncu başına adımda bir kez; aynı state hash). `--bench 400 --sim`; telefonda ölçülecek (`tools/android-bench.sh`). *Sahip geçti (2026-12-08), 07'ye ertelendi.*
- [ ] `[TEST]` 25 dakikalık maçta ısınma ve pil tüketimi ölçümü — *sahip geçti (2026-12-08), 07'ye ertelendi.*

### Tasarım (paralel)
- [x] `[TASARIM]` Düşük LOD modeller: birlik ~300 üçgen, bina ~1.000 üçgen — 2026-12-08: her modelin `_lod1.glb`'si dışa aktarma hattında yapılıyor ve kabul listesi sınırlarını denetliyor; en büyükleri birlikte 263 (koçbaşı), binada 947 (Bizans kasaba merkezi)
- [x] `[TASARIM]` Mobil için doku boyutu kontrolü — 2026-12-08: her model dosyası 1024² atlasını gömüyordu ve motor her dosyanınkini ayrı yüklüyordu (dosya başına 5,6 MB); motor artık aynı görüntüyü paylaşıyor, en çok 5 atlas = 28 MB. İndirmede 958 kopya (30 MB) kalıyor: web haftasında tek atlas dosyasına (`docs/perf.md`, "Textures on a phone")

---

## Hafta 5–6: Web sürümü

- [x] `[OYUN]` `wasm32` derlemesi (`demo-web` kalıbıyla) — 2026-12-08: `web/` crate'i, `tools/web-build.sh` (→ `target/web`); sayfa paketleri indirip `mount` ve `play` çağırıyor. Çizim bütçesi tarayıcıda 1920×1080 piksel (motorunki 640×360, yazılar bulanıktı). Başsız Chrome'da maç ayarları ve maç açıldı (`tools/web-shot.mjs`)
- [x] `[OYUN]` Varlıkları parça parça yükleme: önce menü ve ilk harita, gerisi arka planda — 2026-12-08: `pack` üç paket yazıyor (`data`, `assets`: arayüz/yazı/doku, `models`); sayfa önce modülü ve ilk ikisini indirip maç ayarlarını açıyor (brotli 6,5 MB), modelleri (3,2 MB) ayarlar açıkken indiriyor. Start o sırada "Loading… n%" der ve basılmaz; gelince modeller yeniden aranır (`view::PacksComing`). Chrome'da 5 MB/s kısıtla denendi; Android üç paketi bağlıyor (emülatör)
- [x] `[OYUN]` Yükleme ekranı ve ilerleme çubuğu — 2026-12-08: `web/index.html` modülü ve iki paketi kendisi indiriyor, okunan baytı `files.json`'daki boyutlara göre gösteriyor (sunucu sıkıştırsa da doğru); hata olursa sebebini yazıyor
- [x] `[OYUN]` Web'de fare varsa PC, dokunmatik ekranda mobil kontroller — 2026-12-08: sayfa `(pointer: coarse)` ise oyuna dokunmatik ekran diyor, HUD telefondaki gibi açılıyor; değilse masaüstü düzeni, parmak kullanıldıkça dokunmatiğe dönüyor. Telefonda HUD artık ilk karede parmak boyunda (önceden haritaya ilk dokunuşu bekliyordu). `docs/art/ui.md`, "In the browser"
- [ ] `[YAYIN]` VPS'te HTTPS ile statik barındırma; doğru MIME türleri ve sıkıştırma — 2026-12-08: hazır olan: `tools/web-nginx.conf` (brotli/gzip kopyaları olduğu gibi, `application/wasm`, sürümlü adreslerle kalıcı önbellek, HTTP→HTTPS). Kalan sahibin: alan adı, VPS, certbot, `target/web`'i kopyalamak. *Sahip geçti (2026-12-08), 07'ye ertelendi.*
- [ ] `[TEST]` Chrome, Firefox, Safari'de tam maç — 2026-12-08: Chrome ve Firefox 161'de (başsız) maç açıldı, ilk saniyelerde 60 fps. Linux'ta Firefox'un WebGPU'su `dom.webgpu.enabled` ardında (Windows'ta açık). Safari bu makinede yok. Tam maçı sahip oynayacak. *Sahip geçti (2026-12-08), 07'ye ertelendi.*
- [x] `[TEST]` İndirme boyutunu ölç ve not et — 2026-12-08: ilk ziyaret brotli ile 10,0 MB (wasm 4,9 + varlıklar 5,1), gzip ile 20,3 MB, ham 107 MB. Brotli'nin penceresi modellerdeki atlas kopyalarını kendiliğinden ayıklıyor; derleme `.br`/`.gz` kopyalarını da yazıyor (`docs/perf.md`, "The browser's download")

---

## Kapı — 07'ye geçmeden önce

- [ ] Orta seviye Android telefonda 30 fps ile tam maç oynandı — *07'nin kapısına ertelendi (sahip geçti, 2026-12-08).*
- [ ] Dokunmatik kontrollerle tam maç oynandı (sadece telefonla, fare olmadan) — *07'nin kapısına ertelendi (sahip geçti, 2026-12-08).*
- [ ] Web sürümü VPS'te açılıyor, tarayıcıda tam maç oynandı — *07'nin kapısına ertelendi (sahip geçti, 2026-12-08).*
- [ ] Google Play iç test kanalına APK yüklendi — *07'nin kapısına ertelendi (sahip geçti, 2026-12-08).*
- [ ] *05'ten ertelendi (sahip meşgul, 2026-12-07):* sahip yapay zekâya karşı 5 tam maç oynar, notlarını yazar — *07'ye taşındı (2026-12-08).*
- [ ] *05'ten ertelendi:* yapay zekâya karşı başından sonuna 20–25 dakikalık tam maç oynanıyor; bu maçta tüm sistemler çalışıyor (ekonomi, lojistik, çağlar, uluslar, donanma, bölgeler, EP, sis, mini harita) — *07'ye taşındı (2026-12-08).*
- [ ] *04'ten, 05 üzerinden ertelendi:* sahip her ulusla birer maç oynar (toplam 4), "her ulus farklı hissettiriyor mu?" notlarını yazar — *07'ye taşındı (2026-12-08).*
- [ ] *04'ten, 05 üzerinden ertelendi:* sahip Kıyı haritasında bir kara–deniz maçı oynar — *07'ye taşındı (2026-12-08).*
- [ ] *03'ten, 04 ve 05 üzerinden ertelendi:* sahip 15 dakikalık ekonomi oyununu kendi oynar, Çağ III'e ulaşır; Krallık Çağı'nın 8. dakikada gelmesi geç mi, karar verir (`docs/measurements.md`) — *07'ye taşındı (2026-12-08).*
- [x] *05'ten:* sahip, ilk denge turunda İngiltere çiftliklerinin belgedeki değerlerden (%25 ucuz, %15 hızlı) %15 ve %5'e çekilmesini onaylar ya da geri aldırır (`docs/measurements.md`) — 2026-12-07: onaylandı ("kalsın"); tasarım belgesi sahibin elinde güncellenecek.
