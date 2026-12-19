using System;
using System.Collections.ObjectModel;
using System.Text.Json;
using System.Threading.Tasks;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Input;
using Avalonia.Interactivity;
using Avalonia.Layout;
using Avalonia.Media;
using Avalonia.Threading;
using NetChatClient.Services;
using NetChatShared;

namespace NetChatClient;

public partial class MainWindow : Window {
    private const double MinZoom = 0.6;
    private const double MaxZoom = 2.5;
    private const double ZoomStep = 0.1;

    private readonly WebSocketChatService _chatService = new();
    private readonly UserFormValidationService _formValidator = new();
    private readonly ObservableCollection<string> _messages = new();
    private UserProfile? _userProfile;
    private double _zoomScale = 1.0;
    private bool _isClosing;

    public MainWindow() {
        InitializeComponent();
        LstMessages.ItemsSource = _messages;

        _chatService.StatusChanged += OnStatusChanged;
        _chatService.LogMessageReceived += OnLogMessageReceived;
        _chatService.ErrorOccurred += OnErrorOccurred;

        AddHandler(KeyDownEvent, MainWindow_KeyDown, RoutingStrategies.Tunnel);
        Closing += MainWindow_Closing;
    }

    private async void BtnProfileForm_Click(object? sender, RoutedEventArgs e) {
        await OpenProfileFormAsync();
    }

    private async Task<bool> OpenProfileFormAsync() {
        var formWindow = new ProfileFormWindow(_formValidator, _userProfile);
        bool? saved = await formWindow.ShowDialog<bool?>(this);
        if (saved == true && formWindow.ResultProfile is not null) {
            _userProfile = formWindow.ResultProfile;
            BtnProfileForm.Content = $"Профіль: {_userProfile.Name}";
            return true;
        }
        return false;
    }

    private async void BtnConnect_Click(object? sender, RoutedEventArgs e) {
        var (isValid, error) = _formValidator.Validate(_userProfile);
        if (!isValid) {
            AppendLog($"[Валідація форми]: {error}");
            if (!await OpenProfileFormAsync()) {
                return;
            }
            (isValid, error) = _formValidator.Validate(_userProfile);
            if (!isValid) {
                await ShowDialogAsync("Помилка форми", error);
                return;
            }
        }

        BtnConnect.IsEnabled = false;
        await _chatService.ConnectAsync(TxtServerUrl.Text ?? string.Empty, TimeSpan.FromSeconds(5));
        if (_chatService.IsConnected && _userProfile is not null) {
            await _chatService.SendJoinAsync(_userProfile);
        }
        SyncButtonsState();
    }

    private async void BtnDisconnect_Click(object? sender, RoutedEventArgs e) {
        BtnDisconnect.IsEnabled = false;
        await _chatService.DisconnectAsync();
        SyncButtonsState();
    }

    private async void BtnSend_Click(object? sender, RoutedEventArgs e) {
        await SendCurrentMessageAsync();
    }

    private async void TxtMessage_KeyDown(object? sender, KeyEventArgs e) {
        if (e.Key == Key.Enter) {
            e.Handled = true;
            await SendCurrentMessageAsync();
        }
    }

    private async Task SendCurrentMessageAsync() {
        string text = TxtMessage.Text ?? string.Empty;
        if (string.IsNullOrWhiteSpace(text)) {
            return;
        }

        BtnSend.IsEnabled = false;
        try {
            await _chatService.SendMessageAsync(_userProfile?.Name ?? string.Empty, text);
            TxtMessage.Clear();
        } finally {
            SyncButtonsState();
        }
    }

    // --- Кнопки тестування помилок (п. 5 постановки задачі) ---

    private async void BtnTestTimeout_Click(object? sender, RoutedEventArgs e) {
        if (_chatService.IsConnected) {
            await _chatService.DisconnectAsync();
        }

        string slowUrl = "ws://192.0.2.1:5000/ws";
        if (Uri.TryCreate(TxtServerUrl.Text, UriKind.Absolute, out Uri? baseUri) &&
            (baseUri.Scheme == "ws" || baseUri.Scheme == "wss")) {
            var builder = new UriBuilder(baseUri) { Path = "/ws-slow" };
            slowUrl = builder.Uri.ToString();
        }

        AppendLog($"[Тест]: Спроба підключення до {slowUrl} (тайм-аут 1с)...");
        await _chatService.ConnectAsync(slowUrl, TimeSpan.FromSeconds(1));
        SyncButtonsState();
    }

    private async void BtnTestInvalidUri_Click(object? sender, RoutedEventArgs e) {
        AppendLog("[Тест]: Перевірка некоректного URI 'not-a-websocket-url'...");
        await _chatService.ConnectAsync("not-a-websocket-url", TimeSpan.FromSeconds(2));
        SyncButtonsState();
    }

    private async void BtnTestLocalJson_Click(object? sender, RoutedEventArgs e) {
        const string brokenJson = "{ \"sender\": \"Test\", \"text\": ";
        try {
            _ = ChatMessage.FromJson(brokenJson);
        } catch (JsonException ex) {
            string msg = $"Локальна помилка серіалізації JSON: {ex.Message}";
            AppendLog($"[Тест JSON]: {msg}");
            UpdateStatusIndicator(ConnectionStatus.Error, "Помилка JSON");
            await ShowDialogAsync("Помилка серіалізації", msg);
        }
    }

    private async void BtnTestServerJson_Click(object? sender, RoutedEventArgs e) {
        AppendLog("[Тест]: Відправка некоректного JSON на сервер...");
        await _chatService.SendRawTextAsync("{ broken json payload }");
    }

    // --- Обробники подій сервісу (безпечне оновлення UI через Dispatcher.UIThread) ---

    private void OnStatusChanged(ConnectionStatus status, string text) {
        Dispatcher.UIThread.Post(() => {
            UpdateStatusIndicator(status, text);
            SyncButtonsState();
        });
    }

    private void OnLogMessageReceived(string message) {
        Dispatcher.UIThread.Post(() => AppendLog(message));
    }

    private void OnErrorOccurred(string title, string message) {
        Dispatcher.UIThread.Post(async () => await ShowDialogAsync(title, message));
    }

    private void UpdateStatusIndicator(ConnectionStatus status, string text) {
        TxtStatus.Text = text;
        StatusDot.Fill = status switch {
            ConnectionStatus.Connected => Brushes.LimeGreen,
            ConnectionStatus.Connecting => Brushes.Orange,
            ConnectionStatus.Transferring => Brushes.DeepSkyBlue,
            ConnectionStatus.Error => Brushes.Crimson,
            _ => Brushes.IndianRed
        };
    }

    private void SyncButtonsState() {
        bool connected = _chatService.IsConnected;
        BtnConnect.IsEnabled = !connected;
        BtnDisconnect.IsEnabled = connected;
        BtnSend.IsEnabled = connected;
        BtnTestServerJson.IsEnabled = connected;
        TxtServerUrl.IsEnabled = !connected;
        BtnProfileForm.IsEnabled = !connected;
    }

    private void AppendLog(string message) {
        _messages.Add(message);
        if (_messages.Count > 0) {
            LstMessages.ScrollIntoView(_messages[^1]);
        }
    }

    private async Task ShowDialogAsync(string title, string message) {
        if (_isClosing) return;

        var dialog = new Window {
            Title = title,
            Width = 420,
            Height = 160,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            CanResize = false
        };

        var okButton = new Button {
            Content = "OK",
            HorizontalAlignment = HorizontalAlignment.Right,
            Width = 80
        };
        okButton.Click += (_, _) => dialog.Close();

        dialog.Content = new StackPanel {
            Margin = new Thickness(16),
            Spacing = 14,
            Children = {
                new TextBlock { Text = message, TextWrapping = TextWrapping.Wrap },
                okButton
            }
        };

        await dialog.ShowDialog(this);
    }

    private void MainWindow_KeyDown(object? sender, KeyEventArgs e) {
        if (!e.KeyModifiers.HasFlag(KeyModifiers.Control)) {
            return;
        }

        if ((e.KeyModifiers.HasFlag(KeyModifiers.Shift) && e.Key == Key.OemPlus) || e.Key == Key.Add) {
            SetZoom(_zoomScale + ZoomStep);
            e.Handled = true;
        } else if (e.Key == Key.OemMinus || e.Key == Key.Subtract) {
            SetZoom(_zoomScale - ZoomStep);
            e.Handled = true;
        } else if (e.Key == Key.D0 || e.Key == Key.NumPad0) {
            SetZoom(1.0);
            e.Handled = true;
        }
    }

    private void SetZoom(double newScale) {
        _zoomScale = Math.Clamp(Math.Round(newScale, 2), MinZoom, MaxZoom);
        ZoomTransformControl.LayoutTransform = new ScaleTransform(_zoomScale, _zoomScale);
    }

    private async void MainWindow_Closing(object? sender, WindowClosingEventArgs e) {
        if (_isClosing) return;
        _isClosing = true;
        await _chatService.DisposeAsync();
    }
}
