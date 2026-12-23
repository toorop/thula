import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Pipewire
import qs.Commons
import qs.Commons as Commons

// The pill at the bottom of the window being dictated into: a sound wave while
// recording, three dots while the text is on its way. Same place as Superwhisper's.
//
// The wave is proof of recording, not decoration: it follows the microphone
// linked to Bragi's own recorder. Flat dots = it records but hears nothing.
// Crossed-out microphone = nothing is being recorded.
Item {
  id: root

  readonly property string stateHome: Quickshell.env("XDG_STATE_HOME") || (Quickshell.env("HOME") + "/.local/state")

  // PHASE SCREEN X Y WIDTH HEIGHT, written by bin/bragi.
  readonly property var fields: String(stateFile.text || "").trim().split(" ")
  readonly property string phase: fields[0]
  readonly property bool recording: phase === "recording"
  readonly property bool shown: (recording || phase === "processing") && fields.length === 6
  readonly property var targetScreen: {
    for (var i = 0; i < Quickshell.screens.length; i++)
      if (Quickshell.screens[i].name === fields[1]) return Quickshell.screens[i]
    return null
  }

  WatchedFile { id: stateFile; path: root.stateHome + "/bragi/state" }
  Component.onCompleted: Quickshell.execDetached(["bragi", "_settle"])

  // ---------------------------------------------------------------- microphone

  readonly property var microphone: {
    if (!recording || !Pipewire.linkGroups) return null
    var groups = Pipewire.linkGroups.values
    for (var i = 0; i < groups.length; i++) {
      var source = groups[i].source
      var stream = groups[i].target
      if (source && source.audio && stream && stream.name === "bragi-recorder") return source
    }
    return null
  }

  // Loudest peak since the last bar was drawn, 0 to 1.
  property real loudest: 0
  readonly property int barCount: 11
  property var levels: []
  property bool deaf: false

  // Quickshell gives peaks on PipeWire's cubic scale: 60 * log10 is decibels.
  // A quiet room is below -45 dB, speech near the microphone reaches about -15.
  function loudness(peak) {
    return peak > 0 ? Math.max(0, Math.min(1, (60 * Math.log(peak) / Math.LN10 + 45) / 30)) : 0
  }

  onRecordingChanged: { levels = new Array(barCount).fill(0); loudest = 0; deaf = false }

  PwNodePeakMonitor {
    node: root.microphone
    enabled: !!root.microphone
    onPeakChanged: root.loudest = Math.max(root.loudest, root.loudness(peak))
  }

  // One new bar on the right every 60 ms, the others move left.
  Timer {
    interval: 60
    repeat: true
    running: root.recording
    onTriggered: {
      root.levels = root.levels.slice(1).concat([root.loudest])
      root.loudest = 0
    }
  }

  // The recorder needs a moment to be linked; after a second something is wrong.
  Timer {
    interval: 1000
    running: root.recording && !root.microphone
    onTriggered: root.deaf = true
  }
  onMicrophoneChanged: if (microphone) deaf = false

  // ---------------------------------------------------------------------- pill

  PanelWindow {
    id: pill
    visible: root.shown && !!root.targetScreen
    screen: root.targetScreen
    color: "transparent"
    implicitWidth: 72
    implicitHeight: 32
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "bragi-wave"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    mask: Region {}   // clicks go through to the window below

    // Centred, 16 px above the bottom of the window, never off the screen.
    function clamp(value, max) { return Math.round(Math.max(0, Math.min(value, max))) }
    anchors { top: true; left: true }
    margins {
      left: root.targetScreen ? pill.clamp(Number(root.fields[2]) + (Number(root.fields[4]) - pill.width) / 2, root.targetScreen.width - pill.width) : 0
      top: root.targetScreen ? pill.clamp(Number(root.fields[3]) + Number(root.fields[5]) - pill.height - 16, root.targetScreen.height - pill.height) : 0
    }

    Rectangle {
      anchors.fill: parent
      radius: height / 2
      color: Commons.Color.background
      border.width: 1
      border.color: Qt.alpha(Commons.Color.foreground, 0.25)

      Row {
        anchors.centerIn: parent
        spacing: 2
        visible: root.recording && !root.deaf
        Repeater {
          model: root.barCount
          Rectangle {
            required property int index
            width: 3
            radius: 1.5
            height: 3 + 17 * (root.levels[index] || 0)
            anchors.verticalCenter: parent ? parent.verticalCenter : undefined
            color: Commons.Color.accent
            Behavior on height { NumberAnimation { duration: Style.duration(60) } }
          }
        }
      }

      Text {
        anchors.centerIn: parent
        visible: root.recording && root.deaf
        textFormat: Text.PlainText
        text: "󰍭"
        color: Commons.Color.urgent
        font.family: Style.font.family
        font.pixelSize: 18
      }

      Row {
        id: dots
        anchors.centerIn: parent
        spacing: 6
        visible: !root.recording
        property int lit: 0
        Timer { interval: 180; repeat: true; running: root.shown && dots.visible; onTriggered: dots.lit = (dots.lit + 1) % 3 }
        Repeater {
          model: 3
          Rectangle {
            required property int index
            width: 6; height: 6; radius: 3
            color: Commons.Color.foreground
            opacity: dots.lit === index ? 1 : 0.35
          }
        }
      }
    }
  }
}
