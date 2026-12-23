import QtQuick
import Quickshell
import qs.Commons
import qs.Ui

// Shows and flips the engine behind every dictation key
// (file: ~/.config/omarchy/defaults/dictation, switched by `bragi switch`).
// Chip = Superwhisper, local. Star = Bragi, cloud. While Bragi works, the shape
// changes too (microphone, then hourglass), so it never relies on colour.
BarWidget {
  id: root
  moduleName: "toorop.bragi"
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  readonly property string configHome: Quickshell.env("XDG_CONFIG_HOME") || (Quickshell.env("HOME") + "/.config")
  readonly property string stateHome: Quickshell.env("XDG_STATE_HOME") || (Quickshell.env("HOME") + "/.local/state")
  property string engine: String(backend.text || "").trim()
  property string phase: String(stateFile.text || "").trim().split(" ")[0]
  readonly property bool cloud: engine === "bragi"

  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  WatchedFile { id: backend; path: root.configHome + "/omarchy/defaults/dictation" }
  WatchedFile { id: stateFile; path: root.stateHome + "/bragi/state" }

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: root.phase === "recording" ? "󰍬" : root.phase === "processing" ? "󰔟" : root.cloud ? "󰫢" : "󰘚"
    active: root.phase === "recording"
    tooltipText: root.cloud ? strings.t("tooltip.cloud") : strings.t("tooltip.local")
    onPressed: function(mouseButton) { root.bar.run("bragi switch") }
  }
}
