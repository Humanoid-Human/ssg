use std::{
    fs::{File, read_to_string, create_dir},
    io::Write,
    path::PathBuf,
    process::ExitCode
};

fn create_and_write(path: &str, data: &[u8]) -> Result<(), ExitCode> {
    match File::create_new(path) {
        Ok(mut file) => {
            if let Err(e) = file.write_all(data) {
                eprintln!("{}", e);
                eprintln!("Error: could not write to file '{}'", path);
                return Err(ExitCode::from(3)); 
            }
            Ok(())
        }

        Err(e) => {
            eprintln!("{}", e);
            eprintln!("Error: could not create file '{}'", path);
            Err(ExitCode::from(3))
        } 
    }
}


// generate default files
pub fn gen_default_files() -> Result<(), ExitCode> {
    // create ssg.conf
    create_and_write("ssg.conf", include_str!("defaults/ssg.conf").as_bytes())?; 

    // create all the directories
    let directories = ["src", "static", "include", "_site"];
    for d in directories {
        if let Err(e) = create_dir(d) {
            eprintln!("{}", e);
            eprintln!("Error: could not create directory '{}'", d);
            return Err(ExitCode::from(3));
        }
    }
    
    // create include/template.html
    create_and_write("include/template.html", include_str!("defaults/ssg.conf").as_bytes())?; 

    Ok(())
}

// struct that holds configuration info, for passing around
pub struct Config {
    pub base_dir: PathBuf,
    pub src_path: String,
    pub static_path: String,
    pub site_path: String,
    pub default_title: String,
    pub include_path: String,
    pub template_name: String,
    pub server_port: String,
}

impl Config {
    // new Config from path to ssg.conf
    pub fn new(path: PathBuf) -> Self {
        let mut out = Self {
            base_dir: path.parent().unwrap().to_path_buf(),
            src_path: "".to_string(),
            static_path: "".to_string(),
            site_path: "".to_string(),
            include_path: "".to_string(),
            template_name: "".to_string(),
            default_title: "".to_string(),
            server_port: "".to_string(),
        };

        assert!(path.exists(), "{:?} does not exist", path);
        for line in read_to_string(path)
            .expect("could not open ssg.conf")
            .lines()
        {
            if line.is_empty() {
                continue;
            }
            let mut split = line.splitn(2, ":");
            let key = split.next().unwrap().trim();
            let value = match key {
                "src_path" => &mut out.src_path,
                "static_path" => &mut out.static_path,
                "include_path" => &mut out.include_path,
                "site_path" => &mut out.site_path,
                "default_title" => &mut out.default_title,
                "template_name" => &mut out.template_name,
                "server_port" => &mut out.server_port,
                unknown => {
                    eprintln!("Warning: unknown option {unknown} in ssg.conf");
                    continue;
                }
            };
            if let Some(val) = split.next() {
                *value = val.trim().to_string();
                if let Some(s) = value.strip_prefix("\"") {
                    *value = s.to_string();
                }
                if let Some(s) = value.strip_suffix("\"") {
                    *value = s.to_string();
                }
            } else {
                eprintln!("Warning: empty option {key} in ssg.conf");
            }
        }

        out
    }

    pub fn template_path(&self) -> PathBuf {
        self.base_dir.join(&self.include_path).join(&self.template_name)
    }

    pub fn abs_src(&self) -> PathBuf {
        self.base_dir.join(&self.src_path)
    }

    pub fn abs_static(&self) -> PathBuf {
        self.base_dir.join(&self.static_path)
    }

    pub fn abs_include(&self) -> PathBuf {
        self.base_dir.join(&self.include_path)
    }

    pub fn abs_site(&self) -> PathBuf {
        self.base_dir.join(&self.site_path)
    }
}
