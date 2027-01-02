# The Planet Crafter · Özel sunucu – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Proje sitesi](https://t8ls.github.io/pcds-enhanced/tr/) · [Son sürüm](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Sorun bildir](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · **Türkçe** · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Sağlama toplamları](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · HTTP ve TLS kitaplıkları güncellendi. Oynanış ve kayıt biçimleri değişmedi.

Her oyuncu istasyondan tüm gezegenlerdeki dronları geri çağırabilir. `!pcds drones` her seviyedeki dron sayısını gösterir. Yüksek öncelikli talepler atanmamış işleri devralabilir. Yeni sıralamayı görmek için ışınlayıcı listesini yeniden açın.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Sunucu ayarları → Otomatik üretim menzili (×) (1–10). Varsayılan 1×. 2× seçildiğinde otomatik üretici ve T2 kuluçka makinesi 40 m, T2 fırlatma platformu 30 m uzağa erişir. Oyundaki daire değişmez.

Windows veya Linux üzerinde ortak bir The Planet Crafter dünyası kurun. Sunucu çalıştığı sürece siz çevrimdışıyken bile arkadaşlarınız Steam üzerinden katılabilir.

**The Planet Crafter 2.210 · Steam derlemesi 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Windows ve Linux üzerinde Magnetaris’te yeniden etkinleştirilen tesisler 65 saniyede alüminyum ve buz, 80 saniyede yiyecek üretir. Manyetik araç ışın etkinken nesneleri hareket ettirir. Yıldırım hasarı ve plazma toplama düzeltildi. [Tesis rehberi](docs/MAGNETARIS.md)

## 13 dil · The Planet Crafter 2.210

Başlatıcı oyun arayüzündeki 13 dilin tamamını destekler. İlk açılışta İngilizce kullanılır. Sunucuyu yeniden başlatmadan ve kaydedilmemiş değişiklikleri kaybetmeden pencerenin üstünden dili değiştirin.

UTF-8 kodlu JSON dosyalarını `Languages` klasörüne ekleyip listeyi yeniden açın. Eksik metinler İngilizce gösterilir. Sunucu günlükleri ve Windows iletişim kutuları kendi dilini korur. [Kılavuz (EN)](packaging/windows/MUI-WORLDS.md)

### Dünyalar → Gelişmiş dünya yönetimi

Sunucuyu durdurduktan sonra kontrol noktaları oluşturabilir, yedekleri geri yükleyebilir veya bir kontrol noktasını ayrı bir dünya olarak açabilirsiniz.

> Kayıt aktarımı deneyseldir. Yalnızca kopyalarla deneyin ve ayrı bir yedek saklayın. Prime üzerinde iki oyuncuyla yapılan denemede dünya yerel oyuna ve tekrar sunucuya aktarıldığında envanterler korundu. Ancak oyun ev sahibinin kimliğini sıfırladı ve sunucu diğer oyuncuyu ev sahibi yaptı.

## Eşli oyun iyileştirmeleri

Prime, Skeo ve Toxicity üzerindeki yosun üretimi, hayvanların görünmesi ve yeni yerleştirilen araçların yere inmesi düzeltildi. Aktarımlarda makine filtreleri dikkate alınır. Modüller birleştiğinde kaldırılan kapı ve pencerelerin maliyeti iade edilir. Her gezegen kendi ilerleme kurallarını korur.

## Kurulum

Belirtilen oyun sürümü kendi Steam hesabınızdan kurulmuş olmalıdır. Oyun dosyaları ve Valve kitaplıkları pakete dahil değildir. Güncellemeden önce kaydedin, sunucuyu durdurun ve veri klasörünü yedekleyin.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. .NET Framework 4.8 ve Visual C++ x64 çalışma zamanını kurun. ZIP dosyasını yazma izniniz olan yeni bir klasöre çıkarıp `PCDS-Launcher.exe` dosyasını açın.
2. Steam oyun klasörünü ve ayrı bir veri klasörünü seçin. Klasör ayarlarını yükleyip uygulayın ve bir deneme dünyası başlatın. Davet kodunu özel olarak paylaşın ve başlatıcıyı açık tutun.

**Sunucu ayarları → Klasör ayarlarını yükle → Uygula → Genel bakış → Başlat**

Başlatıcı, Steamworks yükleyicisini bulmanıza yardımcı olur. Yönetim yalnızca yereldir. Windows sürümünde üçüncü taraf WASM eklentileri ve sunucuyu durdurmadan güncelleme desteklenmez.

[Kılavuz (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · Sunucu ayarları / Genel bakış</summary>

![Sunucu ayarları](https://t8ls.github.io/pcds-enhanced/launcher-tr-1.png)

![Genel bakış](https://t8ls.github.io/pcds-enhanced/launcher-tr-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

glibc 2.35 veya daha yenisi gerekir. ZIP dosyasını yeni bir dizine çıkarın ve normal kullanıcı olarak `bash pcds-setup.sh` komutunu çalıştırın. Sistem hizmeti isteğe bağlıdır.

[Kılavuz (EN)](INSTALL.md) · [Kılavuz (DE)](INSTALL.de.md)

## Sık sorulan sorular

**Mod gerekiyor mu?**

Aynı sürümdeki standart Steam istemcisi yeterlidir. Windows üzerinde Steam davetiyle katılın. Doğrudan IP bağlantısı desteklenmez.

**Mevcut kaydımı kullanabilir miyim?**

Bir JSON kopyasını ayrı bir veri klasörüne aktarın. Oyunun kayıt klasörünü sunucu veri klasörü olarak kullanmayın.

**Kimse yokken dünya duraklatılabilir mi?**

Oyuncu yokken duraklat · Dünya zamanını durdurmak için bu seçeneği açın. Sunucu yeni bağlantılara açık kalır.

## [Sorun bildir](https://github.com/t8ls/pcds-enhanced/issues/new)

İşletim sistemini, oyun sürümünü, gezegeni ve sorunu tekrarlamak için gereken adımları belirtin. Davet kodlarını ve kişisel dosya yollarını gizleyin.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## Lisans

perara ve PCDS katkıda bulunanlarının çalışmalarına dayanan bağımsız bir topluluk projesidir. Miju Games veya Valve ile bağlantısı yoktur.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [Lisans](LICENSE) · [Üçüncü taraf bildirimleri](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
