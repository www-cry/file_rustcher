# **File Rustcher**

## ~~quite a shit name for a file searcher~~

File rustcher is a terminal-driven file searcher created in rust that relies on one of Rust' dependencies called ![rust_search](https://docs.rs/rust_search/latest/rust_search/)

The idea behind it was to make an attempt in writing a file explorer that would be faster than standart windows file search function, for speeding up the search some of the following were included:

*   - The windows can easily start the search from the folder the user called for it, in this project you can do kind of the same by pasting the known path to the file.
    - Picking the exact drive for searching to exclude searching in others
    - Picking the exact extension of the searcher file

## Used stack:

Language: Rust

Dependencies: rust_search, sysinfo

Exact versions used by the time the project was finished:

- rust_search = 2.2.1
- sysinfo = 0.40.5

# How to build:

In case you don't have Rust:
- [Download Rust and required extensions for it](https://youtu.be/iJFeo2V7fRc?t=102)

- Clone the repo
**In case you want an exe file**
```
git clone <https://github.com/www-cry/file_rustcher>
cd file_rustcher
cargo run --release
```
> if you don't want an exe just use cargo run without --release
