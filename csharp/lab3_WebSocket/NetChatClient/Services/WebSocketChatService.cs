using System;
using System.IO;
using System.Net.Sockets;
using System.Net.WebSockets;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using NetChatShared;

namespace NetChatClient.Services;

public enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Transferring,
    Error
}

public sealed class WebSocketChatService : IAsyncDisposable {
    private ClientWebSocket? _socket;
    private CancellationTokenSource? _cts;
    private Task? _receiveTask;
    private volatile bool _isUserDisconnecting;
    private readonly SemaphoreSlim _sendLock = new(1, 1);

    public event Action<ConnectionStatus, string>? StatusChanged;
    public event Action<string>? LogMessageReceived;
    public event Action<string, string>? ErrorOccurred;

    public bool IsConnected => _socket is { State: WebSocketState.Open };

    public async Task ConnectAsync(string url, TimeSpan timeout) {
        if (IsConnected) {
            return;
        }

        if (!Uri.TryCreate(url, UriKind.Absolute, out Uri? serverUri) ||
            (serverUri.Scheme != "ws" && serverUri.Scheme != "wss")) {
            const string err = "Некоректна адреса сервера. Використовуйте формат ws://ip:5000/ws або wss://...";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Некоректний URI");
            ErrorOccurred?.Invoke("Помилка валідації", err);
            LogMessageReceived?.Invoke($"[Помилка]: {err}");
            return;
        }

        _socket?.Dispose();
        _cts?.Dispose();

        _socket = new ClientWebSocket();
        _cts = new CancellationTokenSource();
        _isUserDisconnecting = false;

        using var timeoutCts = CancellationTokenSource.CreateLinkedTokenSource(_cts.Token);
        timeoutCts.CancelAfter(timeout);

        try {
            StatusChanged?.Invoke(ConnectionStatus.Connecting, "Підключення...");
            await _socket.ConnectAsync(serverUri, timeoutCts.Token);

            StatusChanged?.Invoke(ConnectionStatus.Connected, "Підключено");
            LogMessageReceived?.Invoke($"[Система]: Підключено до {serverUri}");
            _receiveTask = ReceiveMessagesAsync(_cts.Token);
        } catch (OperationCanceledException) when (!_cts.IsCancellationRequested) {
            const string msg = "Перевищено час очікування підключення (тайм-аут).";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Тайм-аут");
            ErrorOccurred?.Invoke("Тайм-аут підключення", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
            await CleanupAsync();
        } catch (OperationCanceledException) {
            StatusChanged?.Invoke(ConnectionStatus.Disconnected, "Відключено");
            await CleanupAsync();
        } catch (WebSocketException ex) {
            string msg = $"Не вдалося підключитися ({ex.WebSocketErrorCode}): {ex.Message}";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Помилка мережі");
            ErrorOccurred?.Invoke("Помилка підключення", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
            await CleanupAsync();
        } catch (Exception ex) {
            string msg = $"Непередбачена помилка підключення: {ex.Message}";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Помилка");
            ErrorOccurred?.Invoke("Помилка", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
            await CleanupAsync();
        }
    }

    public async Task SendJoinAsync(UserProfile profile) {
        var message = new ChatMessage(profile.Name, "join", DateTimeOffset.Now, MessageType.Join, profile);
        await SendRawTextAsync(message.ToJson());
    }

    public async Task SendMessageAsync(string sender, string text) {
        if (string.IsNullOrWhiteSpace(sender)) {
            ErrorOccurred?.Invoke("Некоректні дані", "Введіть ім'я користувача перед відправкою.");
            return;
        }

        if (string.IsNullOrWhiteSpace(text)) {
            return;
        }

        var message = new ChatMessage(sender.Trim(), text.Trim(), DateTimeOffset.Now, MessageType.Chat);
        string json = message.ToJson();
        await SendRawTextAsync(json);
    }

    public async Task SendRawTextAsync(string rawText) {
        if (_socket is not { State: WebSocketState.Open } || _cts is null) {
            ErrorOccurred?.Invoke("Немає з'єднання", "Спочатку підключіться до сервера.");
            return;
        }

        byte[] data = Encoding.UTF8.GetBytes(rawText);

        await _sendLock.WaitAsync();
        try {
            StatusChanged?.Invoke(ConnectionStatus.Transferring, "Передача даних...");

            using var sendTimeoutCts = CancellationTokenSource.CreateLinkedTokenSource(_cts.Token);
            sendTimeoutCts.CancelAfter(TimeSpan.FromSeconds(5));

            await _socket.SendAsync(
                new ArraySegment<byte>(data),
                WebSocketMessageType.Text,
                endOfMessage: true,
                sendTimeoutCts.Token);

            if (_socket.State == WebSocketState.Open) {
                StatusChanged?.Invoke(ConnectionStatus.Connected, "Підключено");
            }
        } catch (OperationCanceledException) when (!_cts.IsCancellationRequested) {
            const string msg = "Тайм-аут при відправці повідомлення.";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Тайм-аут");
            ErrorOccurred?.Invoke("Помилка відправки", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
        } catch (WebSocketException ex) {
            string msg = $"Обрив з'єднання під час відправки ({ex.WebSocketErrorCode}): {ex.Message}";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Обрив мережі");
            ErrorOccurred?.Invoke("Помилка мережі", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
            await DisconnectAsync();
        } catch (SocketException ex) {
            string msg = $"Помилка сокета ({ex.SocketErrorCode}): {ex.Message}";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Помилка мережі");
            ErrorOccurred?.Invoke("Помилка мережі", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
            await DisconnectAsync();
        } catch (Exception ex) {
            string msg = $"Непередбачена помилка відправки: {ex.Message}";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Помилка");
            ErrorOccurred?.Invoke("Помилка", msg);
            LogMessageReceived?.Invoke($"[Помилка]: {msg}");
        } finally {
            _sendLock.Release();
        }
    }

    public async Task DisconnectAsync() {
        _isUserDisconnecting = true;

        if (_socket is { State: WebSocketState.Open }) {
            try {
                using var closeTimeout = new CancellationTokenSource(TimeSpan.FromSeconds(2));
                await _socket.CloseOutputAsync(WebSocketCloseStatus.NormalClosure, "Client closing", closeTimeout.Token);

                if (_receiveTask is not null) {
                    await Task.WhenAny(_receiveTask, Task.Delay(TimeSpan.FromSeconds(2)));
                }
            } catch {
                // Сокет міг бути вже розірваний сервером або мережею
            }
        }

        if (_cts is { IsCancellationRequested: false }) {
            _cts.Cancel();
        }

        await CleanupAsync();
        StatusChanged?.Invoke(ConnectionStatus.Disconnected, "Відключено");
        LogMessageReceived?.Invoke("[Система]: З'єднання закрито.");
    }

    private async Task ReceiveMessagesAsync(CancellationToken ct) {
        var buffer = new byte[4096];
        bool hasError = false;

        try {
            while (_socket is { State: WebSocketState.Open } && !ct.IsCancellationRequested) {
                using var ms = new MemoryStream();
                WebSocketReceiveResult result;

                do {
                    result = await _socket.ReceiveAsync(new ArraySegment<byte>(buffer), ct);
                    if (result.MessageType == WebSocketMessageType.Close) {
                        if (_socket.State == WebSocketState.CloseReceived) {
                            try {
                                await _socket.CloseOutputAsync(WebSocketCloseStatus.NormalClosure, "Ack", CancellationToken.None);
                            } catch {
                                // Ігноруємо помилку при відповіді на закриття
                            }
                        }

                        if (!_isUserDisconnecting) {
                            LogMessageReceived?.Invoke("[Система]: Сервер закрив з'єднання.");
                        }
                        return;
                    }

                    ms.Write(buffer, 0, result.Count);
                } while (!result.EndOfMessage);

                StatusChanged?.Invoke(ConnectionStatus.Transferring, "Отримання даних...");
                string raw = Encoding.UTF8.GetString(ms.ToArray());

                try {
                    ChatMessage msg = ChatMessage.FromJson(raw);
                    string formatted = msg.Type switch {
                        MessageType.System => $"[{msg.Timestamp:HH:mm:ss}] [Система]: {msg.Text}",
                        MessageType.Error => $"[{msg.Timestamp:HH:mm:ss}] [Помилка сервера]: {msg.Text}",
                        _ => $"[{msg.Timestamp:HH:mm:ss}] {msg.Sender}: {msg.Text}"
                    };
                    LogMessageReceived?.Invoke(formatted);
                } catch (JsonException ex) {
                    LogMessageReceived?.Invoke($"[Помилка серіалізації]: Отримано некоректний JSON ({ex.Message})");
                }

                if (_socket is { State: WebSocketState.Open }) {
                    StatusChanged?.Invoke(ConnectionStatus.Connected, "Підключено");
                }
            }
        } catch (OperationCanceledException) {
            // Штатне скасування при натисканні "Відключитися" або закритті вікна
        } catch (WebSocketException ex) {
            hasError = true;
            string err = $"Мережевий збій ({ex.WebSocketErrorCode}): {ex.Message}";
            StatusChanged?.Invoke(ConnectionStatus.Error, "Обрив зв'язку");
            LogMessageReceived?.Invoke($"[Помилка мережі]: {err}");
        } catch (IOException ex) {
            hasError = true;
            StatusChanged?.Invoke(ConnectionStatus.Error, "Помилка потоку");
            LogMessageReceived?.Invoke($"[Помилка потоку]: {ex.Message}");
        } catch (Exception ex) {
            hasError = true;
            StatusChanged?.Invoke(ConnectionStatus.Error, "Критична помилка");
            LogMessageReceived?.Invoke($"[Критична помилка]: {ex.Message}");
        } finally {
            bool wasCanceledByUser = _isUserDisconnecting || ct.IsCancellationRequested;
            await CleanupAsync();
            if (!wasCanceledByUser && !hasError) {
                StatusChanged?.Invoke(ConnectionStatus.Disconnected, "Відключено");
            }
        }
    }

    private Task CleanupAsync() {
        _socket?.Dispose();
        _socket = null;
        _cts?.Dispose();
        _cts = null;
        _receiveTask = null;
        return Task.CompletedTask;
    }

    public async ValueTask DisposeAsync() {
        await DisconnectAsync();
        _sendLock.Dispose();
    }
}
