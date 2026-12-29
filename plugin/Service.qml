import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Pipewire
import qs.Commons

// The pill at the bottom of the window being dictated into: a sound wave while
// recording, three marks while the text is on its way. Same place as Superwhisper's.
// Wave.qml draws it.
//
// The wave is proof of recording, not decoration: it follows the microphone
// linked to Thula's own recorder. A flat line = it records but hears nothing.
// A cross = nothing is being recorded.
Item {
  id: root

  readonly property string stateHome: Quickshell.env("XDG_STATE_HOME") || (Quickshell.env("HOME") + "/.local/state")

  // PHASE SCREEN X Y WIDTH HEIGHT, written by bin/thula.
  readonly property var fields: String(stateFile.text || "").trim().split(" ")
  readonly property string phase: fields[0]
  readonly property bool recording: phase === "recording"
  readonly property bool shown: (recording || phase === "processing") && fields.length === 6
  readonly property var targetScreen: {
    for (var i = 0; i < Quickshell.screens.length; i++)
      if (Quickshell.screens[i].name === fields[1]) return Quickshell.screens[i]
    return null
  }

  WatchedFile { id: stateFile; path: root.stateHome + "/thula/state" }
  Component.onCompleted: Quickshell.execDetached(["thula", "_settle"])

  // ---------------------------------------------------------------- microphone

  readonly property var microphone: {
    if (!recording || !Pipewire.linkGroups) return null
    var groups = Pipewire.linkGroups.values
    for (var i = 0; i < groups.length; i++) {
      var stream = groups[i].target
      if (stream && stream.name === "thula-recorder") return measurable(groups[i].source, groups)
    }
    return null
  }

  // Quickshell cannot measure the virtual microphone of a program such as EasyEffects:
  // the real one is found behind it, through each effect. The limit is for a loop.
  function measurable(source, groups) {
    for (var steps = 0; source && !source.audio && steps < 50; steps++) {
      var next = null
      for (var i = 0; i < groups.length && !next; i++)
        // The echo canceller also listens to the speakers.
        if (groups[i].target === source && groups[i].source && !groups[i].source.isSink) next = groups[i].source
      source = next
    }
    return source && source.audio ? source : null
  }

  // In decibels, the loudest peak since the last column was drawn.
  property real loudest: silence
  readonly property real silence: -90
  // A quiet room is below this.
  readonly property real quiet: -45
  // How loud this voice is in this microphone. The wave is drawn next to it, so that it
  // moves as much for everybody. Kept from one dictation to the next.
  property real voice: -20
  property var levels: []
  property bool deaf: false

  // Quickshell gives peaks on PipeWire's cubic scale.
  function decibels(peak) { return peak > 0 ? 60 * Math.log(peak) / Math.LN10 : silence }

  // 0 to 1, for a new column. The voice is followed fast when it gets louder, and
  // slowly when it gets lower.
  function level(loudness) {
    if (loudness < quiet) return 0
    voice = loudness > voice ? voice + (loudness - voice) * 0.3 : Math.max(-35, voice - 0.05)
    return Math.max(0, Math.min(1, (loudness - voice + 10) / 12))
  }

  onRecordingChanged: { levels = new Array(wave.columns).fill(0); loudest = silence; deaf = false }

  PwNodePeakMonitor {
    node: root.microphone
    enabled: !!root.microphone
    onPeakChanged: root.loudest = Math.max(root.loudest, root.decibels(peak))
  }

  // One new column on the right every 60 ms, the others move left.
  Timer {
    interval: 60
    repeat: true
    running: root.recording
    onTriggered: {
      root.levels = root.levels.slice(1).concat([root.level(root.loudest)])
      root.loudest = root.silence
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
    implicitWidth: Math.ceil(wave.implicitWidth)
    implicitHeight: Math.ceil(wave.implicitHeight)
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "thula-wave"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    mask: Region {}   // clicks go through to the window below

    // Centred, 16 px above the bottom of the window, never off the screen.
    function clamp(value, max) { return Math.round(Math.max(0, Math.min(value, max))) }
    anchors { top: true; left: true }
    margins {
      left: root.targetScreen ? pill.clamp(Number(root.fields[2]) + (Number(root.fields[4]) - pill.width) / 2, root.targetScreen.width - pill.width) : 0
      top: root.targetScreen ? pill.clamp(Number(root.fields[3]) + Number(root.fields[5]) - pill.height - 16, root.targetScreen.height - pill.height) : 0
    }

    Wave {
      id: wave
      width: implicitWidth; height: implicitHeight
      recording: root.recording
      deaf: root.deaf
      levels: root.levels
      running: root.shown
    }
  }
}
