using System.Collections.Concurrent;
using System.Net.WebSockets;
using System.Text;
using System.Text.Json;
using NetChatShared;

var builder = WebApplication.CreateBuilder(args);
builder.WebHost.UseUrls("http://0.0.0.0:5000");

var app = builder.Build();

app.UseWebSockets(new WebSocketOptions {
    KeepAliveInterval = TimeSpan.FromSeconds(20)
});

var activeConnections = new ConcurrentDictionary<string, ClientSession>();

app.MapGet("/", () => Results.Text("NetChatServer працює. WebSocket-ендпоінт: /ws"));

app.Map("/ws-slow", async context => {
    await Task.Delay(3000, context.RequestAborted);
    context.Response.StatusCode = StatusCodes.Status408RequestTimeout;
});

app.Map("/ws", async context => {
    if (!context.WebSockets.IsWebSocketRequest) {
        context.Response.StatusCode = StatusCodes.Status400BadRequest;
        await context.Response.WriteAsync("Очікується WebSocket-запит.");
        return;
    }

    using WebSocket webSocket = await context.WebSockets.AcceptWebSocketAsync();
    string clientId = Guid.NewGuid().ToString()[..6];
    var session = new ClientSession(clientId, webSocket);
    activeConnections.TryAdd(clientId, session);

    Console.WriteLine($"[+] Клієнт {clientId} підключився ({context.Connection.RemoteIpAddress}). Всього: {activeConnections.Count}");
    await BroadcastAsync(new ChatMessage("Сервер", $"Користувач [{clientId}] приєднався до чату.", DateTimeOffset.Now, MessageType.System));

    try {
        await ReceiveLoopAsync(session, context.RequestAborted);
    } catch (OperationCanceledException) {
        Console.WriteLine($"[*] З'єднання {clientId} скасовано.");
    } catch (WebSocketException ex) {
        Console.WriteLine($"[!] WebSocket-помилка ({clientId}): {ex.WebSocketErrorCode} — {ex.Message}");
    } catch (IOException ex) {
        Console.WriteLine($"[!] Помилка потоку ({clientId}): {ex.Message}");
    } catch (Exception ex) {
        Console.WriteLine($"[!] Непередбачена помилка ({clientId}): {ex.Message}");
    } finally {
        activeConnections.TryRemove(clientId, out _);
        Console.WriteLine($"[-] Клієнт {clientId} відключився. Залишилось: {activeConnections.Count}");

        if (webSocket.State == WebSocketState.CloseReceived) {
            try {
                await webSocket.CloseOutputAsync(WebSocketCloseStatus.NormalClosure, "Closed", CancellationToken.None);
            } catch {
                // Сокет вже закрито
            }
        } else if (webSocket.State == WebSocketState.Open) {
            try {
                await webSocket.CloseAsync(WebSocketCloseStatus.NormalClosure, "Closed", CancellationToken.None);
            } catch {
                // Сокет вже розірвано на рівні мережі
            }
        }

        session.Dispose();
        await BroadcastAsync(new ChatMessage("Сервер", $"Користувач [{clientId}] покинув чат.", DateTimeOffset.Now, MessageType.System));
    }
});

Console.WriteLine("NetChatServer запущено на http://0.0.0.0:5000 (ендпоінт /ws)");
app.Run();

async Task ReceiveLoopAsync(ClientSession session, CancellationToken ct) {
    const int maxMessageBytes = 64 * 1024;
    var buffer = new byte[4096];

    while (session.Socket.State == WebSocketState.Open && !ct.IsCancellationRequested) {
        using var ms = new MemoryStream();
        WebSocketReceiveResult result;

        do {
            result = await session.Socket.ReceiveAsync(new ArraySegment<byte>(buffer), ct);
            if (result.MessageType == WebSocketMessageType.Close) {
                return;
            }

            if (ms.Length + result.Count > maxMessageBytes) {
                var err = new ChatMessage("Сервер", "Повідомлення перевищує ліміт 64 КБ.", DateTimeOffset.Now, MessageType.Error);
                await session.SendTextAsync(err.ToJson(), ct);
                return;
            }

            ms.Write(buffer, 0, result.Count);
        } while (!result.EndOfMessage);

        if (result.MessageType != WebSocketMessageType.Text) {
            var err = new ChatMessage("Сервер", "Підтримуються лише текстові (JSON) повідомлення.", DateTimeOffset.Now, MessageType.Error);
            await session.SendTextAsync(err.ToJson(), ct);
            continue;
        }

        string rawText = Encoding.UTF8.GetString(ms.ToArray());

        try {
            ChatMessage incoming = ChatMessage.FromJson(rawText);
            if (incoming.Type == MessageType.Join && incoming.Profile is not null) {
                string info = $"Дані користувача {incoming.Profile.Name} [{session.Id}] — Email: {incoming.Profile.Email}, Тел: {incoming.Profile.Phone}";
                Console.WriteLine($"[Профіль] {info}");
                await BroadcastAsync(new ChatMessage("Сервер", info, DateTimeOffset.Now, MessageType.System));
                continue;
            }

            var outgoing = incoming with {
                Sender = $"{incoming.Sender} [{session.Id}]",
                Timestamp = DateTimeOffset.Now
            };

            Console.WriteLine($"[{outgoing.Timestamp:HH:mm:ss}] {outgoing.Sender}: {outgoing.Text}");
            await BroadcastAsync(outgoing);
        } catch (JsonException ex) {
            Console.WriteLine($"[!] Помилка десеріалізації від {session.Id}: {ex.Message}");
            var err = new ChatMessage("Сервер", $"Помилка серіалізації JSON: {ex.Message}", DateTimeOffset.Now, MessageType.Error);
            await session.SendTextAsync(err.ToJson(), ct);
        }
    }
}

async Task BroadcastAsync(ChatMessage message) {
    string json = message.ToJson();
    var tasks = activeConnections.Values
        .Where(s => s.Socket.State == WebSocketState.Open)
        .Select(s => s.SendTextAsync(json, CancellationToken.None));

    await Task.WhenAll(tasks);
}

sealed class ClientSession(string id, WebSocket socket) : IDisposable {
    private readonly SemaphoreSlim _sendLock = new(1, 1);

    public string Id { get; } = id;
    public WebSocket Socket { get; } = socket;

    public async Task SendTextAsync(string text, CancellationToken ct) {
        if (Socket.State != WebSocketState.Open) return;

        byte[] bytes = Encoding.UTF8.GetBytes(text);
        await _sendLock.WaitAsync(ct);
        try {
            if (Socket.State == WebSocketState.Open) {
                await Socket.SendAsync(new ArraySegment<byte>(bytes), WebSocketMessageType.Text, true, ct);
            }
        } catch {
            // Ігноруємо помилку відправки в конкретний відключений сокет
        } finally {
            _sendLock.Release();
        }
    }

    public void Dispose() => _sendLock.Dispose();
}
