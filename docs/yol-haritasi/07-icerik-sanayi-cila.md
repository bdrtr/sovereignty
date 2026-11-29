# 07 — İçerik, Sanayi Çağı, cila

**Süre:** 12 hafta (20 Eyl 2027 – 12 Ara 2027)
**Amaç:** Sanayi Çağı, kalan haritalar, eğitim, zorluk seviyeleri, ses, dil ve açık beta.
**Önceki dosya:** `06-mobil-ve-web.md` · **Sonraki dosya:** `08-cok-oyunculu.md`

---

## Hafta 1–4: Sanayi Çağı

- [ ] `[OYUN]` Çağ V geçişi: 1.500 Y, 1.200 A, 500 O; şart: Demir Ray + Topane + İstasyon; EP ×2,5
- [ ] `[OYUN]` Maç ayarı: Sanayi Çağı açık/kapalı; açıkken EP hedefi 8.000
- [ ] `[OYUN]` Binalar: Fabrika (en fazla 3, saniyede 1 kaynak), Telgraf Kulesi, Yıldız Tabya
- [ ] `[OYUN]` Birlikler: Tüfekli Piyade, Ejderha Süvari, Sahra Topu, Buharlı Fırkateyn
- [ ] `[OYUN]` Buharlı Lokomotif: 400 kapasite, rayda 14 m/sn, sefer başına 5 Odun
- [ ] `[OYUN]` Teknolojiler: Buhar Makinesi, Ateşli Silah Reformu, Seri Üretim, Telgraf Ağı, Çelik Döküm, Buharlı Gemi
- [ ] `[OYUN]` Ateşli Silah Reformu: Teberdar, Muhafız, Ağır Arbaletli → Tüfekli Piyade dönüşümü
- [ ] `[OYUN]` Ulusların Sanayi bonusları (Nizam-ı Cedid, Atlı Posta, Saray Atölyeleri, Erken Sanayi)
- [ ] `[OYUN]` Yapay zekâya Sanayi Çağı kararları
- [ ] `[TEST]` Sanayi açık maç süresi: hedef 28–32 dk

### Tasarım (paralel)
- [ ] `[TASARIM]` 4 ulusun Sanayi Çağı mimarisi (Bizans ve Moğol için "yaşasalardı nasıl olurdu" yorumu)
- [ ] `[TASARIM]` Fabrika, Telgraf Kulesi, Yıldız Tabya
- [ ] `[TASARIM]` 5 Sanayi birliği + animasyonları
- [ ] `[TASARIM]` Baca dumanı ve lokomotif buharı (GPU parçacık / duman)

---

## Hafta 5–7: Haritalar, eğitim, zorluk

- [ ] `[OYUN]` Nehir Boyu haritası: 3 sığ geçit, köprü yerleri, nehirde gemiler
- [ ] `[OYUN]` Takımada haritası: her oyuncu kendi adasında
- [ ] `[OYUN]` Eğitim görevi, 6 bölüm: toplama, inşa, ordu, çağ atlama, bölge alma, lojistik
- [ ] `[OYUN]` Zorluk seviyeleri: Kolay, Zor, Sultan
- [ ] `[OYUN]` Yapay zekâ kişilikleri: Fatih, Mimar, Akıncı, Muhafız
- [ ] `[MOTOR #9]` Komut kaydı ve tekrar (replay) API'si
- [ ] `[OYUN]` Maç tekrarını kaydet ve izle; hız ayarı (×1, ×2, ×4)

### Tasarım (paralel)
- [ ] `[TASARIM]` Nehir Boyu ve Takımada görsel setleri
- [ ] `[TASARIM]` Eğitim için vurgu oku ve ipucu kutusu görselleri

---

## Hafta 8–10: Ses, dil ve cila

- [ ] `[OYUN]` Ses kanalları: music, sfx, ui, voice; 3B savaş sesleri
- [ ] `[OYUN]` "Üssüne saldırı var" uyarısı ve kenar oku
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
- [ ] `[MOTOR #9]` motorda yayında, testleri geçiyor
