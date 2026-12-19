using Avalonia;
using System;
using System.Diagnostics;
using System.Threading.Tasks;

namespace NetChatClient;

class Program {
    [STAThread]
    public static void Main(string[] args) {
        // Глобальний перехоплювач неперехоплених виключень у фонових Task-ах
        TaskScheduler.UnobservedTaskException += (_, eventArgs) => {
            Debug.WriteLine($"[UnobservedTaskException] {eventArgs.Exception.Message}");
            eventArgs.SetObserved();
        };

        // Глобальний перехоплювач критичних помилок домену
        AppDomain.CurrentDomain.UnhandledException += (_, eventArgs) => {
            var ex = eventArgs.ExceptionObject as Exception;
            Debug.WriteLine($"[UnhandledException] {ex?.Message}");
        };

        BuildAvaloniaApp().StartWithClassicDesktopLifetime(args);
    }

    public static AppBuilder BuildAvaloniaApp()
        => AppBuilder.Configure<App>()
            .UsePlatformDetect()
#if DEBUG
            .WithDeveloperTools()
#endif
            .WithInterFont()
            .LogToTrace();
}
