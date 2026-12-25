import QtQuick
import QtQuick.Window

// What the pill shows, in the style of the window: black squares on the pale green.
// While recording, one column of squares per moment of voice, the newest on the right.
// While the text is on its way, a full square runs along three. A cross: no microphone.
Item {
  id: root

  property bool recording: false
  property bool deaf: false
  property bool running: true
  // The last moments of voice, 0 to 1, the newest last.
  property var levels: []
  readonly property int columns: 20
  // How many squares column `x` has above its middle. It enters flat on the right and
  // grows on its way: the voice is seen rising.
  function above(x) { return Math.min(Math.round(3 * (levels[x] || 0)), Math.max(0, columns - 2 - x)) }

  readonly property color ink: "#000000"
  readonly property color field: "#a9e6bd"

  // Whole pixels of the screen, whatever its scale: the squares stay sharp and even.
  readonly property real ratio: Screen.devicePixelRatio
  function pixels(size) { return Math.max(1, Math.round(size * ratio)) / ratio }
  readonly property real dot: pixels(3)
  readonly property real step: dot + pixels(1)
  readonly property real line: pixels(2)

  implicitWidth: columns * step - pixels(1) + 2 * (line + pixels(8))
  implicitHeight: 7 * step - pixels(1) + 2 * (line + pixels(2))

  Rectangle { anchors.fill: parent; color: root.ink; antialiasing: false }
  Rectangle {
    x: root.line; y: root.line
    width: root.width - 2 * root.line; height: root.height - 2 * root.line
    color: root.field; antialiasing: false
  }

  // A drawing made of squares. `on(x, y)` says which ones are there.
  component Squares: Grid {
    id: squares
    required property var on
    x: root.pixels((root.width - width) / 2)
    y: root.pixels((root.height - height) / 2)
    spacing: root.step - root.dot
    Repeater {
      model: squares.columns * squares.rows
      Rectangle {
        required property int index
        width: root.dot; height: root.dot
        color: root.ink; antialiasing: false
        // Not `visible`: the grid would close the gap.
        opacity: squares.on(index % squares.columns, Math.floor(index / squares.columns)) ? 1 : 0
      }
    }
  }

  Squares {
    visible: root.recording && !root.deaf
    columns: root.columns; rows: 7
    on: (x, y) => Math.abs(y - 3) <= root.above(x)
  }

  Squares {
    visible: root.recording && root.deaf
    columns: 5; rows: 5; spacing: 0
    on: (x, y) => x === y || x + y === 4
  }

  Row {
    id: marks
    visible: !root.recording
    x: root.pixels((root.width - width) / 2)
    y: root.pixels((root.height - height) / 2)
    spacing: root.dot
    property int lit: 0
    Timer { interval: 180; repeat: true; running: root.running && marks.visible; onTriggered: marks.lit = (marks.lit + 1) % 3 }
    Repeater {
      model: 3
      Item {
        id: mark
        required property int index
        width: 3 * root.dot; height: width
        Squares {
          x: 0; y: 0
          columns: 3; rows: 3; spacing: 0
          on: (x, y) => marks.lit === mark.index || (x + y) % 2 === 0
        }
      }
    }
  }
}
