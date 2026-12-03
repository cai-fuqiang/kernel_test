// main.rs
fn main() {
    println!("libc::CPU_SETSIZE           = {}", libc::CPU_SETSIZE);
    println!("num_cpus       = {}", num_cpus::get());
    let n = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_CONF) };
    println!("sysconf(_SC_NPROCESSORS_CONF) = {}", n);
}
