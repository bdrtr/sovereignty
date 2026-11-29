# Sovereignty — Yapılacaklar Sırası

Bu klasör, [Sovereignty Oyun Tasarım Dokümanı](https://claude.ai/artifact/1tqo8tKVhbiMgcqiVwmKPJ)'ndaki yol haritasının iş listesidir. Doküman "ne yapılacak"ı anlatır, bu dosyalar "hangi sırayla yapılacak"ı gösterir.

## Nasıl kullanılır

1. Dosyaları numara sırasıyla aç. Her dosya bir fazdır.
2. Bir iş bitince kutuyu işaretle: `- [ ]` → `- [x]`.
3. Her dosyanın sonunda bir **Kapı** bölümü var. Kapıdaki tüm kutular işaretlenmeden bir sonraki dosyaya geçme.
4. Dosya içinde işler haftalara bölünmüştür. Aynı hafta içindeki farklı etiketli işler paralel yürüyebilir (sen kod yazarken tasarımcı model yapar).

## Etiketler

| Etiket | Anlamı | Nerede yapılır |
| --- | --- | --- |
| `[MOTOR]` | Gizmo motoruna eklenecek özellik | `bdrtr/Gizmo` deposu |
| `[OYUN]` | Sovereignty oyun kodu | `sovereignty` deposu |
| `[TASARIM]` | Model, doku, animasyon, arayüz, ses | Blender / Higgsfield → `assets/` |
| `[TEST]` | Oynatma, ölçüm, denge | Her iki depo |
| `[YAYIN]` | Mağaza, sunucu, sürüm | GitHub, VPS, Google Play |

Motor işlerindeki `#1`–`#18` numaraları, dokümanın 13. bölümündeki motor tablolarıyla aynıdır.

## Motor işleri için kural

Her `[MOTOR]` işi motorun kendi çalışma düzeniyle biter: özellik → regresyon testi → demo (`--test` modu olan) → `docs/STATUS.md` ve `docs/CAPABILITY_GAPS.md` güncellemesi. Oyun, motora yalnızca o fazda ihtiyaç duyduğu özelliği ekletir.

## Dosyalar

| Dosya | Faz | Süre | Tarih (tam zamanlı) | Kapı |
| --- | --- | --- | --- | --- |
| `01-hazirlik.md` | 0. Hazırlık | 2 hafta | 7 Ara 2026 – 20 Ara 2026 | Altyapı hazır |
| `02-cekirdek-prototip.md` | 1. Çekirdek prototip | 6 hafta | 21 Ara 2026 – 31 Oca 2027 | **Prototip kapısı** |
| `03-ekonomi-caglar-lojistik.md` | 2. Ekonomi, çağlar, lojistik | 8 hafta | 1 Şub 2027 – 28 Mar 2027 | Ekonomi oyunu |
| `04-uluslar-teknoloji-deniz.md` | 3. Uluslar, teknoloji, deniz | 11 hafta | 29 Mar 2027 – 13 Haz 2027 | 4 ulus + donanma |
| `05-egemenlik-sis-yapay-zeka.md` | 4. Egemenlik, sis, yapay zekâ | 8 hafta | 14 Haz 2027 – 8 Ağu 2027 | **Dikey dilim kapısı** |
| `06-mobil-ve-web.md` | 5. Mobil ve web | 6 hafta | 9 Ağu 2027 – 19 Eyl 2027 | Android 30 fps |
| `07-icerik-sanayi-cila.md` | 6. İçerik, Sanayi Çağı, cila | 12 hafta | 20 Eyl 2027 – 12 Ara 2027 | **Beta kapısı** |
| `08-cok-oyunculu.md` | 7. Çok oyunculu | 10 hafta | 13 Ara 2027 – 20 Şub 2028 | **1.0 kapısı** |

Toplam: 63 hafta.

## 1.0 sonrasına kalanlar

- `[MOTOR #11]` iOS desteği (şu an yalnız Google Play)
- `[MOTOR #12]` Platformlar arası determinizm (sabit noktalı matematik)
- Hikâye kampanyası, yeni uluslar (Selçuklu, Frank, Memluk, Kastilya)

## İlerleme

- [x] 01 — Hazırlık (2026-11-29)
- [ ] 02 — Çekirdek prototip
- [ ] 03 — Ekonomi, çağlar, lojistik
- [ ] 04 — Uluslar, teknoloji, deniz
- [ ] 05 — Egemenlik, sis, yapay zekâ
- [ ] 06 — Mobil ve web
- [ ] 07 — İçerik, Sanayi Çağı, cila
- [ ] 08 — Çok oyunculu → **1.0**
