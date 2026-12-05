use crate::config::Config;
use regex_lite::{Captures, Regex};
use std::{
    fs::{self, File, read_to_string},
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};

// runs cleanup and calls walk_dir() for src/ and static/
pub fn run(config: &Config) -> Result<(), ExitCode>{
    let dest = config.abs_site();
    if dest.exists() {
        fs::remove_dir_all(&dest).unwrap();
    }
    fs::create_dir(&dest).unwrap();

    walk_dir(&config.abs_static(), &dest, false, config)?;
    walk_dir(&config.abs_src(), &dest, true, config)?;

    Ok(())
}

// recursively iterates through a directory, converting files if `process` is true, and puts the results in `to`.
fn walk_dir(from: &PathBuf, to: &Path, process: bool, config: &Config) -> Result<(), ExitCode> {
    let dir = match fs::read_dir(from) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}", e);
            eprintln!("Error: could not read directory '{}'", from.display());
            return Err(ExitCode::from(3));
        }
    };
    for entry in dir {
        let error_msg = format!("Error: could not get direntry in {}", &from.display());
        let src_path = entry.expect(&error_msg).path();
        let mut dest_path = to.join(src_path.file_name().unwrap());

        // recurse if dir
        if src_path.is_dir() {
            if (!dest_path.exists() || !dest_path.is_dir())
                && let Err(e) = fs::create_dir(&dest_path) {
                eprintln!("{}", e);
                eprintln!("Error: could not create directory '{}'", dest_path.display());
                return Err(ExitCode::from(3));
            }
            walk_dir(&src_path, &dest_path, process, config)?;
        } else {
            // print file being converted
            if let Ok(rel_path) = src_path.strip_prefix(&config.base_dir) {
                println!("{}", rel_path.display());
            } else {
                println!("Warning: something is weird about path {}", src_path.display());
            }

            let ext = src_path.extension();
            // only process the file if it's not html and `process` is true
            if process && (ext.is_none() || ext.unwrap() != "html") {
                dest_path.set_extension("html");
                let dest_file = File::create(dest_path).unwrap();
                process_file(&read_to_string(&src_path).unwrap(), dest_file, config)?;
            } else {
                // if we don't need to process the file, then just symlink it into the destination
                #[cfg(target_family = "unix")]
                let symlink = std::os::unix::fs::symlink;
                #[cfg(target_family = "windows")]
                let symlink = std::os::windows::fs::symlink_file;

                symlink(&src_path, dest_path).unwrap();
            }
        }
    }

    Ok(())
}


// i sure wonder what `process_file` does
fn process_file(src: &str, mut dest: File, config: &Config) -> Result<(), ExitCode> {
    let mut template_path = Some(config.template_path());
    let (startline, title) = get_metadata(src, config, &mut template_path);

    let mut parse = String::new();
    let mut lines = src.lines();
    
    // skip the metadata stuff
    if startline != 0 { lines.nth(startline).unwrap(); }

    // regex is evil
    // this captures stuff like "{{i thing | key = value }}"
    let incl_re = Regex::new(r"\{\{i (.*?)(?:\s*\|\s*(.*?))?}}").unwrap();
    for line in lines {
        parse.push('\n');

        // do the includes
        let line = incl_re.replace_all(line, includer(config));

        // after including, put it into the thing to be parsed
        parse.push_str(&line);
    }

    // configure md to html converter
    let mut md_options = markdown::Options::gfm();
    md_options.compile.allow_dangerous_html = true;
    md_options.compile.gfm_tagfilter = false;

    // contents of this file
    let page_html = markdown::to_html_with_options(&parse, &md_options).unwrap();

    // if template_path is Some and the path exists, use that
    // otherwise use the default
    let mut template_str = include_str!("defaults/template.html").to_string();

    if let Some(template_path) = template_path {
        if let Ok(tstr) = read_to_string(&template_path) {
            template_str = tstr;
        } else {
            eprintln!(
                "Warning: could not read file '{}', using default template",
                template_path.display()
            );
        }
    }
    
    let full_str = template_str
        .replace("{body}", &page_html)
        .replace("{title}", title);
    
    if let Err(e) = dest.write_all(&full_str.into_bytes()) {
        eprintln!("{}", e);
        eprintln!("Error: could not write to file");
        return Err(ExitCode::from(3));
    }

    Ok(())
}


// get the metadata (just title and template rn) from the top of the page
// and return where the actual page starts + where the 
fn get_metadata<'a>(src: &'a str, config: &'a Config, template: &mut Option<PathBuf>) -> (usize, &'a str) {
    let mut title = config.default_title.as_ref();
    for (num, line) in src.lines().enumerate() {
        if line.is_empty() { continue; }
        if line == "++++" { return (num, title); }

        // very basic key:value parsing
        // didn't feel like adding a dependency for this
        let mut i = line.splitn(2, ": ");
        match i.next().unwrap() {
            "title" => {
                if let Some(t) = i.next() { title = t; }
            }
            "template" => {
                if let Some(p) = i.next() {
                    if p == "none" {
                        *template = None;
                    } else {
                        *template = Some(config.abs_include().join(PathBuf::from(p)));
                    }
                }
            }, 
            _ => (),
        }
    }

    (0, title)
}


// thing for the regex to use to do includes 
fn includer(config: &Config) -> impl FnMut(&Captures) -> String {
    |c: &Captures| {
        // path to the include
        let mut path = config.base_dir.join(&config.include_path).join(&c[1]);

        // if it doesn't exist with empty extension, check the other possible ones
        // but if the user specified an extension don't override it
        if path.extension().is_none() {
            if !path.exists() { path.set_extension("html"); }
            if !path.exists() { path.set_extension("md"); }
        }

        // skip the include
        if !path.exists() {
            eprintln!("Warning: {}{} not found", &config.include_path, &c[1]);
            return c[0].to_string();
        }

        // set up the key = value replacements
        let mut replace_map = Vec::new();
        if let Some(opts) = &c.get(2) {
            for pair in opts.as_str().split("|") {
                let mut kv = pair.splitn(2, "=");
                let key = kv.next().unwrap().trim();
                if let Some(val) = kv.next() {
                    replace_map.push((key, val.trim()));
                }
            }
        }

        // get the file, do the replacements, and then return the string
        include_file(&path, &Some(replace_map))
    }
}


// get a file's data and do the replacements
fn include_file(path: &Path, replace_map: &Option<Vec<(&str, &str)>>) -> String {
    let mut s = read_to_string(path).expect("Error: could not read included file");
    if let Some(replace_map) = replace_map {
        for (key, val) in replace_map {
            // this is just replacing "{key}" with val
            s = s.replace(&format!("{{{}}}", key), val);
        }
    }

    s
}
