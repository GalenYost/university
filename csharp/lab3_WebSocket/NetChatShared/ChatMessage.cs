using System.Text.Json;

namespace NetChatShared;

public enum MessageType {
    Chat,
    System,
    Error,
    Join
}

public sealed record UserProfile(
    string Name,
    string Email,
    string Phone);

public sealed record ChatMessage(
    string Sender,
    string Text,
    DateTimeOffset Timestamp,
    MessageType Type = MessageType.Chat,
    UserProfile? Profile = null) {
    public static readonly JsonSerializerOptions JsonOptions = new() {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase
    };

    public string ToJson() => JsonSerializer.Serialize(this, JsonOptions);

    public static ChatMessage FromJson(string json) {
        var msg = JsonSerializer.Deserialize<ChatMessage>(json, JsonOptions);
        if (msg is null || string.IsNullOrWhiteSpace(msg.Sender) || msg.Text is null) {
            throw new JsonException("Некоректна структура JSON-повідомлення.");
        }

        return msg;
    }
}
