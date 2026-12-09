## Installation
1. [Install cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html) 
2. Install the `ffsel` binary from crates.io by running:
```bash
cargo install ffsel
```

### Compiling from source
Install cargo and the rust toolchain, clone this repo and install with
```bash
cd ffsel && \
    cargo install --path . # binary placed in ~/.cargo/bin/ffsel
```

## Supported systems and firefox versions
Linux-only. May not work with firefox installed via flatpak or snap.  
The script was tested on Debian against firefox 160.0.1, [installed from the mozilla software repository](https://support.mozilla.org/en-US/kb/install-firefox-linux#w_install-firefox-deb-package-for-debian-based-and-ubuntu-based-distributions-recommended). It should work for any firefox binary called `firefox` whose `profiles.ini` file is located in one of the following locations:
- `$HOME/.mozilla/firefox/profiles.ini`
- `$HOME/.config/mozilla/firefox/profiles.ini`

## Usage
Execute `ffsel`, fuzzy-find your firefox profile of choice and hit return to run it. 

### Handling Arguments
Arguments can be passed to firefox itself, like so:
```sh
ffsel -- --search "cool rust projects" # search for "cool rust projects" using your default search engine
ffsel crates.io # visit crates.io
```
Some caveats to be aware of:
- the initial `--` is necessary if your firefox arguments/flags are long (e.g. `--search`) or if they overlap with valid ffsel args (i.e. `-h` or `-v`). The `--` may be safely omitted if passing a URL, as above.
- ffsel always passes the default arguments `--new-instance -P <chosen-profile-name>` to firefox.
- A string passed to `--search` must be enclosed in quotes or double quotes if it contains a space.

## TODO
- proxychains/torsocks compatibility. e.g. `torsocks ffsel` correctly routes traffic from the spawned firefox process through Tor. 
- support multiple binary names (i.e. `firefox-esr`) via an optional config file
