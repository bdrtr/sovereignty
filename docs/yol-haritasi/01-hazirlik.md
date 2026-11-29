# 01 — Hazırlık

**Süre:** 2 hafta (7 Ara 2026 – 20 Ara 2026)
**Amaç:** Kod deposu, veri altyapısı ve görsel kurallar hazır olsun; sonraki fazlarda kimse "nasıl yapacağız" diye durmasın.
**Önceki dosya:** yok · **Sonraki dosya:** `02-cekirdek-prototip.md`

---

## Hafta 1

### Depo ve lisans
- [x] `[OYUN]` GitHub'da herkese açık `sovereignty` deposunu oluştur — https://github.com/bdrtr/sovereignty
- [x] `[OYUN]` `LICENSE-MIT` ve `LICENSE-APACHE` ekle (kod için)
- [x] `[OYUN]` `ASSETS-LICENSE` ekle: modeller, dokular, sesler ekibe ait, tüm hakları saklı
- [x] `[OYUN]` `README.md`: oyunun kısa tanımı, Gizmo'ya bağlantı, lisans ayrımı, derleme komutu
- [x] `[OYUN]` Git LFS'i kur ve `assets/` için ayarla (`.glb`, `.png`, `.ogg`, `.blend`)

### Proje iskeleti
- [x] `[OYUN]` Cargo projesi; `gizmo-engine` bağımlılığı (geliştirme sırasında yerel yol, sürümde git etiketi)
- [x] `[OYUN]` Klasörler: `src/`, `data/`, `assets/`, `docs/`
- [x] `[OYUN]` `docs/` içine tasarım dokümanının bağlantısını ve bu yol haritası dosyalarını koy
- [x] `[OYUN]` Gizmo'daki `demo/src/bin/komutan.rs`'i başlangıç noktası olarak kopyala, derle, çalıştır
- [x] `[OYUN]` CI: derleme + `clippy` + `cargo test` (GitHub Actions)

### Görsel kurallar
- [x] `[TASARIM]` Stil rehberi v1: arazi paleti (düşük doygunluk), birlik/bina paleti (doygun), ışık referansı (sıcak öğleden sonra)
- [x] `[TASARIM]` 8 oyuncu rengi; renk körlüğü simülasyonunda birbirinden ayrılıyor mu kontrol et
- [x] `[TASARIM]` Blender şablon sahnesi: 1 birim = 1 m, 2 m ızgara, oyun kamerası (55° eğim, 35° görüş açısı, 26 m yükseklik)
- [x] `[TASARIM]` Ölçek sayfası: köylü 2,3 m, Ev 4×4 m, Merkez 10×10 m, Kale 14×14 m

---

## Hafta 2

### Veri ve simülasyon temeli
- [x] `[OYUN]` Veri şemaları (serde struct'ları): `UnitDef`, `BuildingDef`, `TechDef`, `NationDef`
- [x] `[OYUN]` `data/units.ron`: Köylü, Milis, Okçu, Hafif Süvari (dokümandaki değerlerle)
- [x] `[OYUN]` `data/buildings.ron`: Merkez, Ev, Kışla, Kereste Kampı
- [x] `[OYUN]` Veri yükleyici: oyun açılışında `data/` okunur, hatalı dosyada anlaşılır hata mesajı verilir
- [x] `[OYUN]` Sabit 20 Hz simülasyon adımı; çizim ara değerle
- [x] `[OYUN]` `CommandQueue` iskeleti: her eylem `Komut { oyuncu, adım, tür }` olarak sıraya girer
- [x] `[OYUN]` `--test` modu: pencere açmadan 60 saniyelik boş maç koşar, CI'da çalışır

### Harita ve kamera
- [x] `[OYUN]` 160×160 m düz test haritası, 80×80 `NavGrid`
- [x] `[OYUN]` RTS kamera: WASD/kenar kaydırma, tekerlekle 18–45 m yakınlaşma, harita sınırları
- [x] `[OYUN]` Veriden birlik yükle ve haritaya koy (renkli kutu olarak yeterli)

### Tasarım hazırlığı
- [x] `[TASARIM]` 13 ortak birliğin siluet eskizleri (siyah siluet testi)
- [x] `[TASARIM]` 4 ulus için mimari moodboard (Osmanlı, Moğol, Bizans, İngiltere) — `docs/art/moodboards.md`
- [x] `[TASARIM]` Ortak insan iskeleti ve at iskeleti taslağı
- [x] `[TASARIM]` Model kabul kontrol listesini Blender'da `.glb` dışa aktarma ön ayarı olarak kur
- [x] `[TASARIM]` İlk `.glb` deneme modelini Gizmo'da aç: ölçek, pivot ve materyal doğru mu — ölçü ve pivot doğru, atlas renkleri doğru; oyuncu rengi boyaması motor eksiği yüzünden 03'te

### Motor hazırlığı
- [x] `[MOTOR]` Gizmo'da `gizmo-rts` crate'inin boş iskeletini aç — boş iskelet yerine Faz 1'in ilk işiyle birlikte açılmasına karar verildi (2026-11-29)

---

## Kapı — 02'ye geçmeden önce

- [x] Depo açık, lisanslar yerinde, CI yeşil
- [x] Oyun açılıyor: boş harita, kamera, veriden yüklenmiş birlikler görünüyor
- [x] `--test` modu CI'da geçiyor (belirlenimcilik özeti CI'da ve yerelde aynı)
- [x] Stil rehberi ve ölçek sayfası ikinizce onaylandı (2026-11-29)
- [x] Tasarımcının bir deneme modeli Gizmo'da doğru ölçek ve renkle göründü — atlas renkleri doğru; oyuncu rengi boyaması motor eksiği yüzünden 03'te
