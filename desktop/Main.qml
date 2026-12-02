import QtQuick
import QtQuick.Window

Window {
    width: 540
    height: 210
    visible: true
    title: qsTr("康复智能体")
    color: "#f6f8f7"

    Column {
        anchors.fill: parent
        anchors.margins: 28
        spacing: 12

        Text {
            text: qsTr("文献目录")
            font.pixelSize: 23
            color: "#193a35"
        }
        Text {
            width: parent.width
            text: sourceDirectory
            textFormat: Text.PlainText
            elide: Text.ElideMiddle
            color: "#526661"
        }
        Text {
            objectName: "sourceCounts"
            width: parent.width
            text: sourceSummary
            wrapMode: Text.Wrap
            font.pixelSize: 18
            color: "#193a35"
        }
    }
}
