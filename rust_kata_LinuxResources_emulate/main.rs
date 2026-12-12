use getset::{Getters, MutGetters, Setters};
use std::any::type_name;
//use serde::{Deserialize, Serialize};

fn type_of<T>(_: &T) -> &'static str {
    type_name::<T>()
}

#[derive(Debug)]
pub struct LinuxCpu {
    count: u32,
}

#[derive(Debug, Getters, MutGetters, Setters)]
pub struct LinuxResources {
    #[getset(get_mut = "pub", get = "pub", set = "pub")]
    /// CPU resource restriction configuration.
    cpu: Option<LinuxCpu>,
}

fn test(
    linux_resources: Option<&LinuxResources>
) -> Option<i32> {


    println!("{}", type_of(&linux_resources));
    println!("{}", type_of(&(linux_resources.as_ref())));
    println!("{}", type_of(&(linux_resources.as_ref()?)));

    println!("compare");
    println!("===linux_resources.as_ref()?");
    println!("{}", type_of(&(linux_resources.as_ref()?.cpu())));
    println!("{}", type_of(&(linux_resources.as_ref()?.cpu().as_ref())));

    println!("===linux_resources?");
    println!("{}", type_of(&(linux_resources?.cpu())));
    println!("{}", type_of(&(linux_resources?.cpu().as_ref())));

    println!("===(*linux_resources?)");
    println!("{}", type_of(&((*linux_resources?).cpu())));
    println!("{}", type_of(&(linux_resources?.cpu().as_ref())));

    println!("===toy");
    println!("{}", type_of(&(linux_resources.as_ref().as_ref().as_ref().as_ref())));
    println!("{}", type_of(&(linux_resources.as_ref().as_ref().as_ref().as_ref()?.cpu().as_ref())));

    let linux_cpus = || -> Option<&LinuxCpu> {
        linux_resources.as_ref()?.cpu().as_ref() 
    }();

    if let Some(cpu) = linux_cpus {
	assert_eq!(cpu.count, 8);
    }
    return Some(0);
}

fn main()
{
    let resources = LinuxResources {
    	cpu: Some(LinuxCpu {count: 8}),
    };

    test(Some(&resources));
}
