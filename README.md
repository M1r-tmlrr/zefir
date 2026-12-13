<p align="center">
  <img src="assets/zefir.png" width="96" alt="Zefir">
</p>

<h1 align="center">Zefir</h1>

<p align="center">
  Windows 11 için şeffaf ve geri alınabilir RAM / CPU iyileştirici.
</p>

<p align="center">
  <a href="../../releases/latest"><b>⬇ Son sürümü indir</b></a>
</p>

---

## Özellikler
- **Servisler:** ne işe yaradığı ve kapatınca neyin eksileceği yazan seçilmiş servis listesi (Güvenli / Dikkatli)
- **Ayarlar:** gereksiz arka plan özellikleri ve zamanlanmış görevler için kayıt defteri ayarları
- **Başlangıç:** açılışta çalışan uygulamaları Görev Yöneticisi gibi açıp kapatma
- **Edge:** isteğe bağlı kaldırma (WebView2'ye dokunulmaz)
- **Geri al:** her değişikliğin ilk değeri yedeklenir, tek tıkla eski haline döner; isteğe bağlı sistem geri yükleme noktası

Güvenlik ve güncelleme servislerine (Microsoft Defender, Windows Update vb.) dokunulmaz.

## Gereksinimler
- Windows 10 / 11 (64 bit)
- Yönetici izni (servis ve sistem ayarlarını değiştirmek için; açılışta UAC sorulur)

## Derleme
[Rust](https://rustup.rs) ve Visual Studio Build Tools (C++) gerekir.

```powershell
powershell -ExecutionPolicy Bypass -File tools\release.ps1
```

Çıktı: `target\release\zefir.exe`

> Değişiklikleri kendi sorumluluğunda uygula. Uygulamadan önce geri yükleme noktası oluşturman önerilir.
