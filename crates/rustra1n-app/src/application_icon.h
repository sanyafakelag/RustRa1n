#pragma once
#include <QGuiApplication>
#include <QIcon>

// CXX-Qt 0.10 does not expose QGuiApplication::setWindowIcon.
inline bool applyRustRa1nIcon() {
    const QIcon icon(QStringLiteral(":/assets/rustra1n.svg"));
    if (icon.pixmap(32).isNull())
        return false;
    QGuiApplication::setWindowIcon(icon);
    return true;
}
