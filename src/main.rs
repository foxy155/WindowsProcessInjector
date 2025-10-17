use std::ffi::CStr;
use std::io;
use windows::Win32::Foundation::*;
use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32First, Process32Next,
    PROCESSENTRY32, TH32CS_SNAPPROCESS

};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_ALL_ACCESS};


fn main() -> windows::core::Result<()> {
    let mut target_name = String::new();
    println!("Enter the name of the process you want to take a snapshot of");
    io::stdin().read_line(&mut target_name);
    let target_name:String = target_name.trim().to_string();

    let mut target_id = String::new();
    println!("Enter the process id of the process you want to take a snapshot of");
    io::stdin().read_line(&mut target_id);
    let target_id : u32 = target_id.trim().parse().unwrap();

    take_snapshot(target_name,target_id);



    Ok(())
}

fn take_snapshot(target_name : String,target_id : u32)
{
    unsafe {
        // make handle and try to take snapshot

        let handle : HANDLE = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).unwrap();
        if handle.clone() ==  INVALID_HANDLE_VALUE{
            panic!("snapshit didnt get created");
        }

        // get DwSize ready
        // makes new instance of the struct processentry32 is the buffer
        let mut entry = PROCESSENTRY32::default();
        // allocates memory for it on the stack
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;

        match Process32First(handle,&mut entry)
        {
            Ok(_) => {
                if allocate_and_write(entry,target_id,target_name.as_str())
                {
                    allocate_memory();
                }
                println!("{:?}",entry);
                while Process32Next(handle,&mut entry).is_ok()
                {
                    if allocate_and_write(entry,target_id,target_name.as_str())
                    {
                        println!("{:?}",entry);
                        allocate_memory();
                        break;
                    }

                }
            },
            Err(e) => println!("ERROR : {}", e)
        }



        CloseHandle(handle);

    }
}

fn allocate_and_write(entry : PROCESSENTRY32,target_id : u32,target_name : &str) -> bool
{

    unsafe
    {
        let cstr = CStr::from_ptr(entry.szExeFile.as_ptr());
        let exe_name = cstr.to_str().unwrap();

        if exe_name == target_name || entry.th32ProcessID == target_id
        {
            return true
        }
    }
    return false
}

fn allocate_memory()
{
    println!("memory allocated good job dude");
}


//let process_handle = OpenProcess(PROCESS_ALL_ACCESS,false,entry.th32ProcessID);