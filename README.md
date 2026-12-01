# torx-settings

System settings for Torx, a standalone window with a category sidebar
(Appearance, Desktop & Dock, Applications, Displays, Sound, Network,
Bluetooth, Power, Notifications). Appearance, the default terminal and
similar options are written to `~/.config/torx/config.jsonc` and applied
live with `torxctl reload`. The other panes are placeholders for now.

Check out `torx-libs` next to this repo first.

## Build

    cargo build --release

GPL-3.0 licensed, see LICENSE.
