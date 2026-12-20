import QtQuick 2.0;
import calamares.slideshow 1.0;

Presentation {
    id: presentation
    function onActivate() { }
    function onLeave() { }
    Slide {
        Rectangle { anchors.fill: parent; color: "#1e1e24" }
        Image { id: logo; source: "logo.png"; width: 96; height: 96; anchors.centerIn: parent; anchors.verticalCenterOffset: -60 }
        Text {
            anchors.top: logo.bottom; anchors.topMargin: 24; anchors.horizontalCenter: parent.horizontalCenter
            color: "#f2f0ed"; font.pixelSize: 22; horizontalAlignment: Text.AlignHCenter
            text: "Installation de Claude OS en cours…<br/><font size='3' color='#a8a5a2'>Cela prend 10 à 20 minutes sur un petit PC. Ne l'éteins pas.</font>"
        }
    }
}
