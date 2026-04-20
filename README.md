# Rayon Ntapi Arch Poc

Bu proje, Windows yerel API (NTAPI) yapılarını ve doğrudan sistem çağrılarını (Direct Syscalls) kullanarak paralel bir dosya tarama mimarisini simüle etmeyi hedefler. Temel odak noktası, yüksek seviyeli kütüphane bağımlılıklarını minimize ederek sistem çekirdeği ile doğrudan iletişim kurmak ve bu süreci çok çekirdekli sistemlerde optimize etmektir.

## Amaç ve Hedef

Projenin temel amacı, standart dosya sistemi kütüphaneleri yerine çekirdek düzeyindeki veri yapılarını (UNICODE_STRING, OBJECT_ATTRIBUTES) manuel olarak taklit ederek bir mimari kanıtı (PoC) sunmaktır. Yazılım, Rayon kütüphanesinin "Work-Stealing" algoritmasını kullanarak tarama işlemini dinamik olarak iş parçacıklarına dağıtmayı ve işlemci verimliliğini artırmayı hedefler.

## İşlem Akışı

1. Dinamik Syscall Yönetimi: SyscallManager yapısı ile ilgili sistem çağrısının servis numarası (SSN) belirlenir.
2. Bellek Hizalama: NTAPI ile uyumlu çalışabilmek adına veri yapıları #[repr(C)] özniteliği ile bellek dizilimine uygun hale getirilir.
3. Çekirdek İletişimi: asm! makrosu üzerinden x64 yazmaçları manuel olarak yönetilerek syscall tetiklenir.
4. Paralel İş Dağıtımı: Bulunan alt dizinler bir vektöre aktarılır ve Rayon üzerinden iş parçacıkları arasında paylaştırılır.
5. Özyinelemeli Kontrol: current_depth parametresi ile tarama derinliği kontrol edilerek sistem kaynaklarının aşırı tüketimi önlenir.

## Teknik Analiz

* ABI Uyumluluğu: UNICODE_STRING ve OBJECT_ATTRIBUTES yapılarının ham bellek üzerinde Windows kernel beklentilerine göre hizalanmasıdır.
* Register Yönetimi: raw_syscall fonksiyonu içerisinde rcx, rdx, r8 ve r9 yazmaçlarının manuel manipülasyonu ile parametre aktarımı gerçekleştirilir.
* Work Stealing Algoritması: into_par_iter() kullanımıyla, işini bitiren thread'lerin diğer thread'lerin kuyruğundaki tarama görevlerini devralmasını sağlar.
* Safe Wrapper Katmanı: Ham işaretçilerin (raw pointers) ve unsafe blokların, Rust'ın güvenli tür sistemine (Safe Rust) uygun metodlarla sarmalanmasıdır.

## Kullanım

```bash
cargo run
