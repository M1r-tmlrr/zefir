
use std::collections::HashMap;
use windows::Win32::System::Services::*;
use windows::core::{HSTRING, PCWSTR};

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Start {
    Auto,
    Delayed,
    Manual,
    Disabled,
}

impl Start {
    pub fn label(self) -> &'static str {
        match self {
            Start::Auto => "Otomatik",
            Start::Delayed => "Gecikmeli",
            Start::Manual => "Gerektiğinde",
            Start::Disabled => "Kapalı",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Safe,
    Careful,
}

pub struct Entry {
    pub name: &'static str,
    pub title: &'static str,
    pub what: &'static str,
    pub loses: &'static str,
    pub risk: Risk,
    pub suggest: Start,
    pub group: &'static str,
}

pub const GROUPS: &[&str] = &[
    "Telemetri ve tanılama",
    "Kullanmadığın özellikler",
    "Donanım ve giriş",
    "Oturum servisleri",
    "Performans",
    "Ağ ve paylaşım",
    "Oyun ve Xbox",
];

pub const EDGE_GROUP: &str = "Microsoft Edge";

pub const CATALOG: &[Entry] = &[
    Entry { name: "DiagTrack", title: "Telemetri", what: "Kullanım verisini Microsoft'a gönderir.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Telemetri ve tanılama" },
    Entry { name: "dmwappushservice", title: "WAP push iletileri", what: "Telemetri ile birlikte çalışan mesaj yönlendiricisi.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Telemetri ve tanılama" },
    Entry { name: "WerSvc", title: "Hata raporlama", what: "Çöken uygulamaların raporunu Microsoft'a yollar.", loses: "Çökme raporları gönderilmez.", risk: Risk::Safe, suggest: Start::Disabled, group: "Telemetri ve tanılama" },
    Entry { name: "InventorySvc", title: "Envanter ve uyumluluk", what: "Kurulu yazılımları tarayıp uyumluluk verisi toplar.", loses: "Sürüm yükseltme uyumluluk kontrolü geç çalışır.", risk: Risk::Careful, suggest: Start::Manual, group: "Telemetri ve tanılama" },
    Entry { name: "DPS", title: "Tanı ilkesi", what: "Sorun algılama ve otomatik sorun giderme.", loses: "Windows sorun gidericileri çalışmaz.", risk: Risk::Careful, suggest: Start::Manual, group: "Telemetri ve tanılama" },
    Entry { name: "whesvc", title: "Sistem durumu deneyimleri", what: "Sistem sağlığı ölçümlerini toplar.", loses: "", risk: Risk::Safe, suggest: Start::Manual, group: "Telemetri ve tanılama" },
    Entry { name: "PcaSvc", title: "Program uyumluluk yardımcısı", what: "Eski programlarda uyumluluk sorunlarını izler.", loses: "Eski programlar için uyumluluk uyarıları gelmez.", risk: Risk::Careful, suggest: Start::Manual, group: "Telemetri ve tanılama" },
    Entry { name: "AMD Crash Defender Service", title: "AMD çökme raporlayıcı", what: "AMD sürücüsü çökünce rapor toplar.", loses: "", risk: Risk::Safe, suggest: Start::Manual, group: "Telemetri ve tanılama" },

    Entry { name: "MapsBroker", title: "Çevrimdışı haritalar", what: "İndirilmiş haritaları günceller.", loses: "Haritalar uygulamasının çevrimdışı haritaları.", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "lfsvc", title: "Konum", what: "Uygulamalara konum bilgisini verir.", loses: "Hava durumu ve harita uygulamaları konumu bulamaz.", risk: Risk::Careful, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "RetailDemo", title: "Mağaza tanıtım modu", what: "Mağazalardaki vitrin bilgisayarları için.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "Fax", title: "Faks", what: "Faks gönderip alma.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "PhoneSvc", title: "Telefon", what: "Telefon durumunu bilgisayardaki uygulamalara bildirir.", loses: "Telefon Bağlantısı ile arama.", risk: Risk::Careful, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "WpcMonSvc", title: "Ebeveyn denetimleri", what: "Aile hesabı kısıtlamalarını uygular.", loses: "Aile güvenliği kısıtlamaları.", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "Spooler", title: "Yazdırma biriktiricisi", what: "Yazıcılara iş gönderir.", loses: "Yazıcıya ve PDF'e yazdırma.", risk: Risk::Careful, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "TrkWks", title: "Dağıtılmış bağlantı izleme", what: "Ağdaki dosyalar taşınınca kısayolları günceller.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "WSAIFabricSvc", title: "Windows yapay zekâ bileşenleri", what: "Recall, Click to Do gibi yerel yapay zekâ özelliklerini barındırır.", loses: "Windows'un yerleşik yapay zekâ özellikleri.", risk: Risk::Careful, suggest: Start::Manual, group: "Kullanmadığın özellikler" },

    Entry { name: "SysMain", title: "SysMain (Superfetch)", what: "Sık açılan uygulamaları önceden RAM'e yükler.", loses: "SSD'de fark azdır; HDD'de uygulamalar biraz geç açılır.", risk: Risk::Careful, suggest: Start::Disabled, group: "Performans" },
    Entry { name: "WSearch", title: "Arama dizini", what: "Dosyaları dizinleyerek Başlat aramasını hızlandırır.", loses: "Dosya içeriğinde arama yavaşlar; uygulama araması çalışır.", risk: Risk::Careful, suggest: Start::Disabled, group: "Performans" },

    Entry { name: "LanmanServer", title: "Dosya paylaşımı sunucusu", what: "Bu bilgisayardaki klasörleri ağa açar.", loses: "Başkaları bu PC'deki paylaşılan klasörlere erişemez.", risk: Risk::Careful, suggest: Start::Manual, group: "Ağ ve paylaşım" },
    Entry { name: "lmhosts", title: "NetBIOS yardımcısı", what: "Eski tip ağ adı çözümleme.", loses: "", risk: Risk::Safe, suggest: Start::Manual, group: "Ağ ve paylaşım" },
    Entry { name: "iphlpsvc", title: "IP yardımcısı", what: "IPv6 geçiş tünelleri (Teredo, 6to4).", loses: "Bazı eski oyunlarda Teredo ile eşleşme.", risk: Risk::Careful, suggest: Start::Manual, group: "Ağ ve paylaşım" },
    Entry { name: "SSDPSRV", title: "SSDP bulma", what: "Ağdaki UPnP cihazlarını arar.", loses: "Ağdaki medya cihazları kendiliğinden görünmez.", risk: Risk::Careful, suggest: Start::Disabled, group: "Ağ ve paylaşım" },
    Entry { name: "CDPSvc", title: "Bağlı cihazlar platformu", what: "Telefon Bağlantısı ve Yakındakilerle paylaş için cihaz bulur.", loses: "Telefon Bağlantısı, yakın paylaşım.", risk: Risk::Careful, suggest: Start::Manual, group: "Ağ ve paylaşım" },

    Entry { name: "XblAuthManager", title: "Xbox Live kimlik doğrulama", what: "Xbox uygulamaları ve Game Pass oturumu.", loses: "Game Pass / Xbox uygulaması oyunları.", risk: Risk::Careful, suggest: Start::Manual, group: "Oyun ve Xbox" },
    Entry { name: "XblGameSave", title: "Xbox bulut kayıtları", what: "Xbox oyunlarının kayıtlarını eşitler.", loses: "Game Pass oyunlarında bulut kayıt.", risk: Risk::Careful, suggest: Start::Manual, group: "Oyun ve Xbox" },
    Entry { name: "XboxNetApiSvc", title: "Xbox Live ağ hizmeti", what: "Xbox çok oyunculu bağlantıları.", loses: "Xbox ağı üzerinden çok oyunculu.", risk: Risk::Careful, suggest: Start::Manual, group: "Oyun ve Xbox" },

    Entry { name: "diagsvc", title: "Tanılama yürütme", what: "Microsoft'un uzaktan istediği tanılama komutlarını çalıştırır.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Telemetri ve tanılama" },
    Entry { name: "wercplsupport", title: "Sorun raporları paneli", what: "Denetim Masası'ndaki sorun raporları sayfasını besler.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Telemetri ve tanılama" },
    Entry { name: "WdiSystemHost", title: "Tanılama sistemi", what: "Tanı ilkesi servisinin sistem tarafı.", loses: "Windows sorun gidericileri çalışmaz.", risk: Risk::Careful, suggest: Start::Disabled, group: "Telemetri ve tanılama" },
    Entry { name: "WdiServiceHost", title: "Tanılama servisi", what: "Tanı ilkesi servisinin servis tarafı.", loses: "Windows sorun gidericileri çalışmaz.", risk: Risk::Careful, suggest: Start::Disabled, group: "Telemetri ve tanılama" },

    Entry { name: "AppMgmt", title: "Uygulama yönetimi", what: "Kurumsal ağlarda grup ilkesiyle yazılım dağıtımı.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "SEMgrSvc", title: "Ödeme ve NFC", what: "NFC ile temassız ödeme yapan cihazlar için.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "WalletService", title: "Cüzdan", what: "Windows cüzdanı uygulamalarına veri sağlar.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "autotimesvc", title: "Hücresel saat", what: "Saati mobil şebekeden ayarlar; SIM kartlı cihazlar için.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "WMPNetworkSvc", title: "Media Player ağ paylaşımı", what: "Windows Media Player kitaplığını ağa açar.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "PushToInstall", title: "Uzaktan uygulama yükleme", what: "Store'dan başka cihazda seçtiğin uygulamayı bu PC'ye kurar.", loses: "Web'deki Store'dan bu PC'ye uzaktan kurma.", risk: Risk::Safe, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "fhsvc", title: "Dosya Geçmişi", what: "Klasörlerini harici diske düzenli yedekler.", loses: "Dosya Geçmişi yedeklemesi.", risk: Risk::Careful, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "icssvc", title: "Mobil etkin nokta", what: "Bu PC'nin internetini Wi-Fi ile paylaşır.", loses: "Ayarlar'daki Mobil etkin nokta.", risk: Risk::Careful, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },
    Entry { name: "P9RdrService", title: "WSL dosya erişimi", what: "Linux dağıtımlarının dosyalarını Dosya Gezgini'nde açar.", loses: "WSL kullanıyorsan \\\\wsl$ erişimi.", risk: Risk::Careful, suggest: Start::Disabled, group: "Kullanmadığın özellikler" },

    Entry { name: "SCardSvr", title: "Akıllı kart", what: "Kart okuyucudaki akıllı kartlara erişim (e-imza, kurumsal kart).", loses: "e-İmza ve akıllı kart girişleri.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "ScDeviceEnum", title: "Akıllı kart cihazları", what: "Takılan akıllı kart okuyucularını tanır.", loses: "e-İmza ve akıllı kart girişleri.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "WbioSrvc", title: "Biyometrik giriş", what: "Parmak izi ve yüz tanıma (Windows Hello).", loses: "Windows Hello parmak izi ve yüz girişi.", risk: Risk::Careful, suggest: Start::Manual, group: "Donanım ve giriş" },
    Entry { name: "SensorService", title: "Algılayıcılar", what: "Dizüstü ve tabletlerde ivmeölçer, ışık sensörü.", loses: "Dizüstünde otomatik döndürme ve parlaklık.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "SensrSvc", title: "Algılayıcı izleme", what: "Ortam ışığına göre parlaklık ayarı.", loses: "Dizüstünde uyarlamalı parlaklık.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "SensorDataService", title: "Algılayıcı verisi", what: "Sensör verisini uygulamalara aktarır.", loses: "Dizüstünde sensör kullanan uygulamalar.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "PenService", title: "Kalem", what: "Dokunmatik ekran kalemi ayarları.", loses: "Kalem kısayolları. Grafik tablet (OpenTabletDriver) etkilenmez.", risk: Risk::Safe, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "DisplayEnhancementService", title: "Görüntü iyileştirme", what: "Dizüstünde içeriğe göre parlaklık ayarı.", loses: "Dizüstünde içeriğe uyarlamalı parlaklık.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "TapiSrv", title: "Telefon API", what: "Modem ve eski telefon donanımı.", loses: "Çevirmeli modem bağlantıları.", risk: Risk::Safe, suggest: Start::Disabled, group: "Donanım ve giriş" },
    Entry { name: "ShellHWDetection", title: "Otomatik Kullan", what: "USB bellek takınca ne yapılacağını soran pencere.", loses: "Disk takınca açılan Otomatik Kullan penceresi.", risk: Risk::Careful, suggest: Start::Disabled, group: "Donanım ve giriş" },

    Entry { name: "cbdhsvc", title: "Pano geçmişi", what: "Win+V pano geçmişi ve cihazlar arası pano.", loses: "Win+V geçmişi. Normal kopyala-yapıştır çalışır.", risk: Risk::Careful, suggest: Start::Manual, group: "Oturum servisleri" },
    Entry { name: "CDPUserSvc", title: "Bağlı cihazlar (oturum)", what: "Telefon Bağlantısı ve yakın paylaşımın oturum tarafı.", loses: "Telefon Bağlantısı, yakın paylaşım.", risk: Risk::Careful, suggest: Start::Manual, group: "Oturum servisleri" },
    Entry { name: "PimIndexMaintenanceSvc", title: "Kişi verileri", what: "Posta ve Kişiler uygulamaları için kişi dizini.", loses: "Posta ve Kişiler'de kişi araması.", risk: Risk::Careful, suggest: Start::Disabled, group: "Oturum servisleri" },
    Entry { name: "UnistoreSvc", title: "Kullanıcı verisi deposu", what: "Posta, takvim ve kişiler verisini saklar.", loses: "Yerleşik Posta ve Takvim uygulamaları.", risk: Risk::Careful, suggest: Start::Disabled, group: "Oturum servisleri" },
    Entry { name: "OneSyncSvc", title: "Posta eşitleme", what: "Posta, takvim ve kişileri hesaplarınla eşitler.", loses: "Yerleşik Posta ve Takvim eşitlemesi.", risk: Risk::Careful, suggest: Start::Disabled, group: "Oturum servisleri" },
    Entry { name: "MessagingService", title: "Kısa mesaj", what: "SIM kartlı cihazlarda SMS.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Oturum servisleri" },
    Entry { name: "CloudBackupRestoreSvc", title: "Bulut yedekleme", what: "Windows Yedekleme uygulamasının OneDrive'a ayar yedeği.", loses: "Windows Yedekleme uygulaması.", risk: Risk::Careful, suggest: Start::Disabled, group: "Oturum servisleri" },
    Entry { name: "PrintWorkflowUserSvc", title: "Yazdırma iş akışı", what: "Yazıcı uygulamalarının yazdırma penceresi uzantıları.", loses: "Bazı yazıcıların özel yazdırma seçenekleri.", risk: Risk::Careful, suggest: Start::Disabled, group: "Oturum servisleri" },
    Entry { name: "CaptureService", title: "Ekran yakalama", what: "Uygulamaların ekranı ya da bir pencereyi yakalamasını sağlar.", loses: "Ekran Alıntısı Aracı, OBS pencere yakalama, Discord ekran paylaşımı.", risk: Risk::Careful, suggest: Start::Manual, group: "Oturum servisleri" },
    Entry { name: "NPSMSvc", title: "Şimdi çalan", what: "Ses tuşlarına basınca çıkan medya penceresi ve medya kontrolleri.", loses: "Medya penceresi ve görev çubuğundaki medya kontrolleri.", risk: Risk::Careful, suggest: Start::Manual, group: "Oturum servisleri" },
    Entry { name: "WpnUserService", title: "Bildirimler (oturum)", what: "Uygulama bildirimlerini ve bildirim merkezini çalıştırır.", loses: "Hiçbir uygulamanın bildirimi görünmez (Discord, Steam dahil).", risk: Risk::Careful, suggest: Start::Auto, group: "Oturum servisleri" },

    Entry { name: "DusmSvc", title: "Veri kullanımı", what: "Ağ başına veri sayacı ve ölçülü bağlantı sınırları.", loses: "Ayarlar'daki veri kullanımı ve veri sınırı.", risk: Risk::Careful, suggest: Start::Disabled, group: "Performans" },
    Entry { name: "QWAVE", title: "Ses ve video ağ kalitesi", what: "Ev ağında medya akışı için bant genişliği ölçer.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Performans" },

    Entry { name: "lltdsvc", title: "Ağ haritası", what: "Ağ ve Paylaşım Merkezi'ndeki ağ haritasını çizer.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: "Ağ ve paylaşım" },
    Entry { name: "WFDSConMgrSvc", title: "Wi-Fi Direct", what: "Kablosuz ekrana yansıtma ve Wi-Fi Direct yazıcılar.", loses: "Miracast ile kablosuz ekran yansıtma.", risk: Risk::Careful, suggest: Start::Disabled, group: "Ağ ve paylaşım" },
    Entry { name: "RasMan", title: "Uzaktan erişim", what: "VPN ve çevirmeli bağlantıları yönetir.", loses: "Windows'un yerleşik VPN bağlantıları.", risk: Risk::Careful, suggest: Start::Disabled, group: "Ağ ve paylaşım" },
    Entry { name: "SstpSvc", title: "SSTP tüneli", what: "SSTP türü VPN bağlantıları.", loses: "SSTP VPN'leri.", risk: Risk::Careful, suggest: Start::Disabled, group: "Ağ ve paylaşım" },
    Entry { name: "TermService", title: "Uzak Masaüstü sunucusu", what: "Başka bir cihazdan bu PC'ye Uzak Masaüstü ile bağlanmayı sağlar.", loses: "Bu PC'ye Uzak Masaüstü ile bağlanma. Dışarıya bağlanmak çalışır.", risk: Risk::Careful, suggest: Start::Disabled, group: "Ağ ve paylaşım" },
    Entry { name: "SharedAccess", title: "İnternet bağlantısı paylaşımı", what: "Bu PC'yi başka cihazlar için yönlendirici yapar.", loses: "İnternet paylaşımı.", risk: Risk::Careful, suggest: Start::Disabled, group: "Ağ ve paylaşım" },

    Entry { name: "BcastDVRUserService", title: "Oyun kaydı ve yayın", what: "Game Bar ile oyun kaydı ve yayın.", loses: "Game Bar kaydı.", risk: Risk::Careful, suggest: Start::Disabled, group: "Oyun ve Xbox" },

    Entry { name: "edgeupdate", title: "Edge güncelleyici", what: "Edge'i ve uygulamaların kullandığı WebView2'yi günceller.", loses: "WebView2 güvenlik güncellemeleri de gecikir; Gerektiğinde yeterli.", risk: Risk::Careful, suggest: Start::Manual, group: EDGE_GROUP },
    Entry { name: "edgeupdatem", title: "Edge güncelleyici (ikinci)", what: "Güncelleyicinin isteğe bağlı çalışan ikinci kopyası.", loses: "", risk: Risk::Safe, suggest: Start::Manual, group: EDGE_GROUP },
    Entry { name: "MicrosoftEdgeElevationService", title: "Edge yükseltme servisi", what: "Edge'in yönetici izni gerektiren işleri.", loses: "", risk: Risk::Safe, suggest: Start::Disabled, group: EDGE_GROUP },
];

pub const CRITICAL: &[&str] = &[
    "RpcSs", "RpcEptMapper", "DcomLaunch", "LSM", "BrokerInfrastructure", "SystemEventsBroker", "Power", "PlugPlay",
    "ProfSvc", "UserManager", "Schedule", "Winmgmt", "EventLog", "EventSystem", "SENS", "gpsvc", "CryptSvc", "KeyIso",
    "SamSs", "VaultSvc", "Appinfo", "AppXSvc", "StateRepository", "camsvc", "CoreMessagingRegistrar", "Audiosrv",
    "AudioEndpointBuilder", "BFE", "mpssvc", "Dhcp", "Dnscache", "nsi", "NlaSvc", "netprofm", "Wcmsvc",
    "LanmanWorkstation", "WinDefend", "MDCoreSvc", "WdNisSvc", "SecurityHealthService", "wscsvc", "webthreatdefsvc",
    "webthreatdefusersvc", "Sense", "TrustedInstaller", "wuauserv", "UsoSvc", "WaaSMedicSvc", "BITS", "sppsvc",
    "LicenseManager", "ClipSVC", "TokenBroker", "TimeBrokerSvc", "TextInputManagementService", "FontCache", "Themes",
    "DispBrokerDesktopSvc", "DeviceAssociationService", "DeviceInstall", "DsmSvc", "hidserv", "UdkUserSvc",
    "WpnService", "StorSvc", "InstallService", "DoSvc", "NcbService", "RmSvc", "W32Time", "WlanSvc",
    "WinHttpAutoProxySvc", "SgrmBroker", "msiserver", "seclogon", "Netman", "NgcSvc", "NgcCtnrSvc", "AppIDSvc",
    "EFS", "CertPropSvc", "ShellHost", "Dot3Svc", "WManSvc", "AudioSrv", "AarSvc", "BthAvctpSvc", "bthserv",
    "FrameServer", "FrameServerMonitor", "UserDataSvc",
];

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub start: Start,
    pub running: bool,
    pub pid: u32,
}

#[derive(Clone, Debug)]
pub struct Other {
    pub name: String,
    pub display: String,
    pub pid: u32,
    pub start: Start,
    pub critical: bool,
}

struct Sc(SC_HANDLE);
impl Drop for Sc {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseServiceHandle(self.0);
        }
    }
}

fn manager(access: u32) -> windows::core::Result<Sc> {
    unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), access).map(Sc) }
}

fn open(m: &Sc, name: &str, access: u32) -> windows::core::Result<Sc> {
    unsafe { OpenServiceW(m.0, &HSTRING::from(name), access).map(Sc) }
}

const SERVICES_KEY: &str = r"SYSTEM\CurrentControlSet\Services";
const USER_SERVICE: u32 = 0x40;

fn delayed(name: &str) -> bool {
    use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(format!(r"{SERVICES_KEY}\{name}"))
        .and_then(|k| k.get_value::<u32, _>("DelayedAutostart"))
        .map(|v| v == 1)
        .unwrap_or(false)
}

pub fn template_of(name: &str) -> &str {
    match name.rsplit_once('_') {
        Some((base, suffix))
            if (4..=6).contains(&suffix.len()) && suffix.chars().all(|c| c.is_ascii_hexdigit()) && !base.is_empty() =>
        {
            base
        }
        _ => name,
    }
}

struct Listed {
    name: String,
    display: String,
    pid: u32,
    running: bool,
}

fn pwstr(p: windows::core::PWSTR) -> String {
    if p.is_null() { String::new() } else { unsafe { p.to_string().unwrap_or_default() } }
}

fn enum_all(m: &Sc) -> Vec<Listed> {
    let mut out = Vec::new();
    unsafe {
        let (mut need, mut count) = (0u32, 0u32);
        let _ = EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, None, &mut need, &mut count, None, PCWSTR::null());
        let mut buf = vec![0u64; (need as usize).div_ceil(8) + 512];
        let bytes = std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, buf.len() * 8);
        if EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, Some(bytes), &mut need, &mut count, None, PCWSTR::null()).is_err() {
            return out;
        }
        let items = std::slice::from_raw_parts(buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW, count as usize);
        for it in items {
            let st = it.ServiceStatusProcess;
            out.push(Listed {
                name: pwstr(it.lpServiceName),
                display: pwstr(it.lpDisplayName),
                pid: st.dwProcessId,
                running: st.dwCurrentState != SERVICE_STOPPED,
            });
        }
    }
    out
}

fn config(m: &Sc, name: &str) -> Option<(Start, bool)> {
    let s = open(m, name, SERVICE_QUERY_CONFIG).ok()?;
    unsafe {
        let mut need = 0u32;
        let _ = QueryServiceConfigW(s.0, None, 0, &mut need);
        let mut buf = vec![0u64; (need as usize).div_ceil(8).max(1)];
        let cfg = buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW;
        QueryServiceConfigW(s.0, Some(cfg), (buf.len() * 8) as u32, &mut need).ok()?;
        let start = match (*cfg).dwStartType {
            SERVICE_AUTO_START if delayed(name) => Start::Delayed,
            SERVICE_AUTO_START | SERVICE_BOOT_START | SERVICE_SYSTEM_START => Start::Auto,
            SERVICE_DISABLED => Start::Disabled,
            _ => Start::Manual,
        };
        Some((start, (*cfg).dwServiceType.0 & USER_SERVICE != 0))
    }
}

pub fn query_all(pid_name: &HashMap<u32, String>) -> (HashMap<String, State>, Vec<Other>) {
    let Ok(m) = manager(SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE) else {
        return Default::default();
    };
    let list = enum_all(&m);
    let mut states = HashMap::new();
    for e in CATALOG {
        let Some((start, _)) = config(&m, e.name) else { continue };
        let live = list.iter().find(|l| l.running && (l.name == e.name || template_of(&l.name) == e.name));
        states.insert(
            e.name.to_string(),
            State { start, running: live.is_some(), pid: live.map_or(0, |l| l.pid) },
        );
    }
    let mut others = Vec::new();
    for l in &list {
        let base = template_of(&l.name);
        if !l.running || states.contains_key(base) {
            continue;
        }
        let host = pid_name.get(&l.pid).map(|s| s.eq_ignore_ascii_case("svchost.exe")).unwrap_or(false);
        if !host {
            continue;
        }
        let Some((start, _)) = config(&m, base) else { continue };
        let display = match l.display.rsplit_once('_') {
            Some((d, _)) if base != l.name => d.to_string(),
            _ => l.display.clone(),
        };
        others.push(Other {
            name: base.to_string(),
            display,
            pid: l.pid,
            start,
            critical: CRITICAL.iter().any(|c| c.eq_ignore_ascii_case(base)),
        });
    }
    others.sort_by(|a, b| a.critical.cmp(&b.critical).then(a.display.to_lowercase().cmp(&b.display.to_lowercase())));
    (states, others)
}

pub fn is_critical(name: &str) -> bool {
    CRITICAL.iter().any(|c| c.eq_ignore_ascii_case(name))
}

pub fn set(name: &str, to: Start) -> Result<(), String> {
    if is_critical(name) {
        return Err("Windows için gerekli, değiştirilmez".into());
    }
    let m = manager(SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE).map_err(|e| e.message())?;
    let per_user = config(&m, name).map(|(_, u)| u).unwrap_or(false);
    if per_user {
        set_template(name, to)?;
        for l in enum_all(&m).iter().filter(|l| l.name != name && template_of(&l.name) == name) {
            let _ = set_scm(&m, &l.name, to);
        }
        return Ok(());
    }
    set_scm(&m, name, to)
}

fn set_template(name: &str, to: Start) -> Result<(), String> {
    use winreg::{RegKey, enums::*};
    let k = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(format!(r"{SERVICES_KEY}\{name}"), KEY_SET_VALUE)
        .map_err(|e| e.to_string())?;
    let v: u32 = match to {
        Start::Auto | Start::Delayed => 2,
        Start::Manual => 3,
        Start::Disabled => 4,
    };
    k.set_value("Start", &v).map_err(|e| e.to_string())?;
    if to == Start::Delayed {
        k.set_value("DelayedAutostart", &1u32).map_err(|e| e.to_string())?;
    } else {
        let _ = k.delete_value("DelayedAutostart");
    }
    Ok(())
}

fn set_scm(m: &Sc, name: &str, to: Start) -> Result<(), String> {
    let s = open(m, name, SERVICE_CHANGE_CONFIG | SERVICE_STOP | SERVICE_START | SERVICE_QUERY_STATUS)
        .map_err(|e| e.message())?;
    let ty = match to {
        Start::Auto | Start::Delayed => SERVICE_AUTO_START,
        Start::Manual => SERVICE_DEMAND_START,
        Start::Disabled => SERVICE_DISABLED,
    };
    unsafe {
        ChangeServiceConfigW(
            s.0,
            ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
            ty,
            SERVICE_ERROR(SERVICE_NO_CHANGE),
            PCWSTR::null(),
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
        .map_err(|e| e.message())?;
        if matches!(to, Start::Auto | Start::Delayed) {
            let info = SERVICE_DELAYED_AUTO_START_INFO { fDelayedAutostart: (to == Start::Delayed).into() };
            let _ = ChangeServiceConfig2W(s.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, Some(&info as *const _ as *const _));
        }
        let mut st = SERVICE_STATUS::default();
        match to {
            Start::Disabled | Start::Manual => {
                let _ = ControlService(s.0, SERVICE_CONTROL_STOP, &mut st);
            }
            Start::Auto | Start::Delayed => {
                let _ = StartServiceW(s.0, None);
            }
        }
    }
    Ok(())
}
