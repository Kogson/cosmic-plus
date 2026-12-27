# The parts besides the desktop

`../install.sh` installs them, if you pick them. `install-bar.sh` builds only the bar's buttons.

| Part | What it is |
|---|---|
| `app` | The Cosmic Plus app, with a page for each installed part. |
| `kosmicplayer` | [KosmicPlayer](https://github.com/Kogson/KosmicPlayer), the media player and its settings window, from its own repo. Change it there. |
| `status-hub.patch` | [Status Hub](https://github.com/marcelogomes90/cosmic-ext-applet-status-hub) 1.6.0, the folder for hidden icons, with an arrow that turns instead of the three dots. |
| `bar-button` (in the same patch) | A bar button like COSMIC's own, but as wide as asked for. COSMIC's have a fixed width, so the icons cannot be spaced evenly with them. |
| `settings` | The settings of the bar that this spacing is made for. |

The installer leaves the bar's settings alone. To use the ones from here, which replaces what is in the bar on both sides
of the apps:

    cp settings/size_wings settings/padding_overlap settings/plugins_wings ~/.config/cosmic/com.system76.CosmicPanel.Panel/v1/
    mkdir -p ~/.config/cosmic/com.system76.CosmicPanelButton/v1
    cp settings/button-configs ~/.config/cosmic/com.system76.CosmicPanelButton/v1/configs

Get the media player along with a fresh copy of this repo: `git clone --recurse-submodules`. To take over a newer version
of it: `git submodule update --remote kosmicplayer`, then commit.
