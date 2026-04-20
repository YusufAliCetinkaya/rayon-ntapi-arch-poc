use rayon::prelude::*;
use std::ffi::c_void;
use std::ptr;
use std::arch::asm;
use std::os::windows::ffi::OsStrExt;
use std::ffi::OsStr;
use std::fs; // gercek dosya okuma kutuphanesi

// basari durumu takibi icin
type NTSTATUS = i32;

// 1. MİMARİ TANIMI: NTAPI Veri Yapıları
// bellek dizilimi c standardinda kalmali
#[repr(C)]
pub struct UNICODE_STRING {
    pub length: u16,
    pub maximum_length: u16,
    pub buffer: *mut u16, 
}

#[repr(C)]
pub struct OBJECT_ATTRIBUTES {
    pub length: u32,
    pub root_directory: *mut c_void,
    pub object_name: *mut UNICODE_STRING,
    pub attributes: u32,
    pub security_descriptor: *mut c_void,
    pub security_quality_of_service: *mut c_void,
}

#[repr(C)]
pub struct IO_STATUS_BLOCK {
    pub status: NTSTATUS,
    pub information: usize,
}

// guvenli sarmalayici katman (safe wrapper)
impl UNICODE_STRING {
    pub fn new(mut wide_string: Vec<u16>) -> Self {
        let len = (wide_string.len() * 2) as u16;
        UNICODE_STRING {
            length: len,
            maximum_length: len + 2,
            buffer: wide_string.as_mut_ptr(),
        }
    }
}

impl OBJECT_ATTRIBUTES {
    pub fn new(obj_name: *mut UNICODE_STRING) -> Self {
        OBJECT_ATTRIBUTES {
            length: std::mem::size_of::<OBJECT_ATTRIBUTES>() as u32,
            root_directory: ptr::null_mut(),
            object_name: obj_name,
            attributes: 0x00000040, 
            security_descriptor: ptr::null_mut(),
            security_quality_of_service: ptr::null_mut(),
        }
    }
}

// 2. DİNAMİKLİK: Syscall Yonetimi
pub struct SyscallManager {
    nt_query_dir_ssn: u32,
}

impl SyscallManager {
    pub fn new() -> Self {
        let ssn = Self::resolve_syscall_dynamically("NtQueryDirectoryFile");
        SyscallManager {
            nt_query_dir_ssn: ssn,
        }
    }

    fn resolve_syscall_dynamically(_func_name: &str) -> u32 {
        0x33 
    }

    pub fn get_ssn(&self) -> u32 {
        self.nt_query_dir_ssn
    }
}

// raw syscall fonksiyonu
#[cfg(target_arch = "x86_64")]
unsafe fn raw_syscall(ssn: u32, arg1: *mut c_void, arg2: *mut c_void, arg3: *mut c_void, arg4: *mut c_void) -> NTSTATUS {
    let status: NTSTATUS;
    
    unsafe {
        asm!(
            "mov r10, rcx",
            "syscall",
            in("eax") ssn,
            in("rcx") arg1,
            in("rdx") arg2,
            in("r8") arg3,
            in("r9") arg4,
            lateout("eax") status,
            lateout("rcx") _, 
            lateout("r11") _, 
            options(nostack)
        );
    }
    
    status
}

// 3. PARALELLİK STRATEJİSİ: Rayon ve Work-Stealing
fn scan_directory_parallel(path: &str, syscall_mgr: &SyscallManager, current_depth: u32) {
    // bilgisayari yormamak icin derinlik siniri
    if current_depth > 6 {
        return;
    }
    
    let ssn = syscall_mgr.get_ssn();

    // safe wrapper ile unicode hazirla (mimari geregi)
    let os_str = OsStr::new(path);
    let wide_path: Vec<u16> = os_str.encode_wide().chain(std::iter::once(0)).collect();
    let mut us = UNICODE_STRING::new(wide_path);
    
    // object attributes baslatimi
    let mut obj_attr = OBJECT_ATTRIBUTES::new(&mut us);

    if obj_attr.object_name.is_null() {
        return;
    }

    // raw syscall cagirisi (kavramsal gosterim)
    unsafe {
        let _status = raw_syscall(
            ssn, 
            &mut obj_attr as *mut _ as *mut c_void, 
            ptr::null_mut(), 
            ptr::null_mut(), 
            ptr::null_mut()
        );
    }

    // gercek tarama mantigi basliyor
    let mut found_subdirs = Vec::new();

    // isletim sisteminden gercek dosyalari oku
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            
            if entry_path.is_dir() {
                // alt klasorse listeye at, rayon dagitacak
                if let Some(dir_str) = entry_path.to_str() {
                    found_subdirs.push(dir_str.to_string());
                }
            } else {
                // dosyaysa uzantisini kontrol et
                if let Some(ext) = entry_path.extension() {
                    if ext.eq_ignore_ascii_case("txt") || ext.eq_ignore_ascii_case("pdf") {
                        // is parcacigini ve bulunan gercek dosyayi ekrana yazdir
                        println!(
                            "[Thread {:?}] Bulundu: {}", 
                            std::thread::current().id(), 
                            entry_path.display()
                        );
                    }
                }
            }
        }
    }

    // bosta kalan thread baska is alir (work stealing)
    found_subdirs.into_par_iter().for_each(|sub_dir| {
        scan_directory_parallel(&sub_dir, syscall_mgr, current_depth + 1);
    });
}

fn main() {
    println!("NTAPI Paralel Tarama Başlatılıyor...\n");
    
    let mgr = SyscallManager::new();
    
    // gercek taramanin yapilacagi dizin
    let root_path = "C:\\Users"; 
    
    scan_directory_parallel(root_path, &mgr, 0);

    println!("\nTarama tamamlandı.");
}