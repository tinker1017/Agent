#include "rehab_ffi.h"

#include <QCommandLineParser>
#include <QDebug>
#include <QDir>
#include <QGuiApplication>
#include <QLibrary>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QTextStream>
#include <QUrl>
#include <QVariant>
#include <cstdio>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QCommandLineParser parser;
    parser.addHelpOption();
    parser.addOption({QStringLiteral("sources"), QStringLiteral("Document directory"),
                      QStringLiteral("directory")});
    parser.addOption({QStringLiteral("check"), QStringLiteral("Check the QML view and exit")});
    parser.process(app);
    if (!parser.positionalArguments().isEmpty())
        parser.showHelp(2);

    const auto libraryPath = QDir(app.applicationDirPath())
                                 .filePath(QStringLiteral(REHAB_LIBRARY_NAME));
    QLibrary library(libraryPath);
    const auto countSources = reinterpret_cast<decltype(&rehab_count_sources)>(
        library.resolve("rehab_count_sources"));
    if (!countSources) {
        qCritical().noquote() << libraryPath << library.errorString();
        return 1;
    }

    const auto directory = parser.isSet("sources") ? parser.value("sources")
                                                    : qEnvironmentVariable("REHAB_SOURCES");
    if (parser.isSet("sources") && directory.isEmpty())
        parser.showHelp(2);
    QString summary = QStringLiteral("通过 --sources 或 REHAB_SOURCES 指定文献目录。");
    RehabSourceCounts counts{};
    if (!directory.isEmpty()) {
        const auto utf8 = directory.toUtf8();
        const auto status = countSources(utf8.constData(), &counts);
        if (status != REHAB_OK) {
            qCritical().noquote() << "Cannot scan" << directory << "(status" << status << ")";
            return 1;
        }
        summary = QStringLiteral("Markdown %1 份，HTML %2 份").arg(counts.markdown).arg(counts.html);
    }

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("sourceDirectory", directory);
    engine.rootContext()->setContextProperty("sourceSummary", summary);
    engine.load(QUrl(QStringLiteral("qrc:/Main.qml")));
    if (engine.rootObjects().isEmpty())
        return 1;

    if (parser.isSet("check")) {
        const auto *label = engine.rootObjects().first()->findChild<QObject *>("sourceCounts");
        if (!label || label->property("text").toString() != summary) {
            qCritical() << "QML did not display the source summary";
            return 1;
        }
        QTextStream report(stdout);
        if (directory.isEmpty())
            report << "sources=unconfigured" << Qt::endl;
        else
            report << "markdown=" << counts.markdown << " html=" << counts.html << Qt::endl;
        return 0;
    }
    return app.exec();
}
