# ssg
Simple static site generator from Markdown.

## Usage
`ssg init`: Initializes the current directory by generating the `_site`, `src`,
and `include` directories, as well as `ssg.conf` and `include/template.html`.

`ssg build`: Builds all source files. This command will remove everything in `_site`,
and rebuild using the contents of `src` and `static`.

`ssg server`: Does `ssg build` and then starts a localhost server, on port 8000 by default.

## Directory Structure
- `src/`: Files that should be processed by the tool. Files ending in `.html`
  will not be processed, and will be symlinked directly into `_site`.
- `static/`: Files that should be included in the site but not processed, such
  as images, stylesheets, etc. These files will be symlinked directly into
  `_site/`.
- `include/`: Files for including into files in `src/` (see
  [includes](#features)).
- `_site/`: Generated HTML files, and stuff from `static`. Do not edit files in
  this directory, as they are removed and re-created when the `ssg build` or
  `ssg server` is run.
- `ssg.conf`: Configuration file.

## Configuration
Configuration is in `ssg.conf`. There exist the following options:

- `src_path`
- `static_path`
- `include_path`
- `site_path`
- `template_name`
- `default_title`
- `server_port`

Modify them with the syntax `option: value`.

## Features
The first section of a file in `src`, separated from the main content by `++++`,
is the frontmatter. It may contain the following variables, set using `key:
value` syntax:

- `title`: Title of the page.
- `template`: Name of the page template to use. If "none" is specified, uses the
  built-in template (the one you get when you first do `ssg init`).

All of the above variables are optional, as is the frontmatter itself. Set
defaults in `ssg.conf`.

### Templates
A template is an HTML file that provides header and other stuff for use when
generating a page. See `src/defaults/template.html` for an example, or run `ssg
init` somewhere and look at `include/template.html`. In the template, `{body}`
is replaced with the HTML produced by processing your actual markdown file.

### Includes
`{{i filename}}` attempts to copy the contents of `include/filename` into the
file during processing. If this file does not exist, and `filename` does not
have a file extension, then the file extensions `.html` and `.md` will be
checked. The include path can be changed in the configuration. Recursive
includes are not supported; only includes present in the original file will be
processed.

Replacements can be defined in the include statement; for example, the following
snippet will include the file `include/page` (or `include/page.html`, or
`include/page.md`, in that order), with every instance of `{foo}` replaced with
`bar`, and every instance of `{baz}` replaced with `boo`.

```
{{i page | foo = bar | baz = boo }}
```

### Title replacement
The string `{title}` will be replaced with the title of the page, wherever it
appears, after all other processing.

## Dependencies
`ssg` uses the following libraries:
- [`markdown`](https://crates.io/crates/markdown)
- [`regex-lite`](https://crates.io/crates/regex-lite)

## Building
Clone the repo and build with `cargo`.

## To-do:
- Better (centralized) error handling
- Incremental build
- Some way of auto-generating an index of all pages
