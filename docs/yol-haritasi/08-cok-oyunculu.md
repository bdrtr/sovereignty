# 08 — Çok oyunculu

**Süre:** 10 hafta (13 Ara 2027 – 20 Şub 2028)
**Amaç:** PC, Android ve web oyuncuları aynı maçta oynasın; sunucu kendi VPS'inde, 10 eş zamanlı maç.
**Önceki dosya:** `07-icerik-sanayi-cila.md` · **Sonraki dosya:** yok — bu dosyanın kapısı **1.0**'dır.

---

## Hafta 1–3: Yetkili sunucu

- [ ] `[OYUN]` Sunucu ikili dosyası: simülasyonu görüntüsüz (headless) koşar (`gizmo-net` client-server + `server` crate)
- [ ] `[OYUN]` İstemciler yalnız komut gönderir; sunucu komutları adım numarasıyla uygular
- [ ] `[OYUN]` Sunucu her oyuncuya yalnız gördüğü birimlerin durumunu gönderir (sis hilesine karşı)
- [ ] `[OYUN]` İstemcide ara değer (`interpolation`) ve kendi komutlarında tahmin (`prediction`)
- [ ] `[OYUN]` Gecikme göstergesi (ping)
- [ ] `[TEST]` İki PC ile yerel ağda 1v1 maç

---

## Hafta 4–5: Web ağı

- [ ] `[MOTOR #10]` Web için ağ taşıyıcısı (WebSocket veya WebTransport), `gizmo-net` ile aynı API
- [ ] `[MOTOR #10]` Demo + test; belgeler güncellendi
- [ ] `[OYUN]` Web istemcisini yeni taşıyıcıya bağla
- [ ] `[TEST]` PC + web 1v1 maç

---

## Hafta 6–7: Lobi ve maç akışı

- [ ] `[OYUN]` Lobi: oda oluştur, oda koduyla katıl, hazır ol, ulus ve renk seçimi
- [ ] `[OYUN]` Basit eşleşme: 1v1 sırası
- [ ] `[OYUN]` 2v2: takım EP havuzu, 9.000 hedef
- [ ] `[OYUN]` Kopma ve yeniden bağlanma (60 sn içinde dönerse maç sürer)
- [ ] `[OYUN]` Teslim olma; takım oyununda birimler arkadaşa geçer
- [ ] `[OYUN]` Maç sonu: tekrar (replay) dosyasını indir

### Tasarım (paralel)
- [ ] `[TASARIM]` Lobi ve arkadaş ekranları
- [ ] `[TASARIM]` Rozet görselleri

---

## Hafta 8–9: Sunucu ve yük testi

- [ ] `[YAYIN]` VPS'e sunucu kurulumu: servis olarak çalışır, çökünce yeniden başlar, günlük kaydı tutar
- [ ] `[YAYIN]` Sunucu sürümü ile istemci sürümü uyuşmazsa anlaşılır uyarı
- [ ] `[TEST]` Yük testi: 10 eş zamanlı maç (botlarla); işlemci ve bellek ölçümü
- [ ] `[TEST]` Çapraz platform maçı: PC + Android + web aynı maçta
- [ ] `[TEST]` Kötü ağ testi: 200 ms gecikme ve %2 paket kaybıyla maç

---

## Hafta 10: 1.0 yayını

- [ ] `[YAYIN]` GitHub Releases: 1.0 etiketi, PC derlemeleri, değişiklik notları
- [ ] `[YAYIN]` VPS: web 1.0 ve oyun sunucusu
- [ ] `[YAYIN]` Google Play: kapalı testten üretim kanalına
- [ ] `[YAYIN]` README ve GitHub sayfası: oyun, motor ve lisans ayrımı (kod açık, varlıklar saklı)
- [ ] `[MOTOR]` Gizmo README'sine Sovereignty'yi motorun vitrin oyunu olarak ekle

---

## Kapı — 1.0

- [ ] PC, Android ve web birlikte 1v1 ve 2v2 çevrim içi maç oynandı
- [ ] VPS 10 eş zamanlı maçı kaldırıyor
- [ ] `[MOTOR #10]` motorda yayında, testleri geçiyor
- [ ] GitHub, VPS ve Google Play'de 1.0 yayında

**Sovereignty 1.0 tamam.** Sonraki adımlar için `00-OKU-BENI.md` → "1.0 sonrasına kalanlar".
