using System.Text.RegularExpressions;
using NetChatShared;

namespace NetChatClient.Services;

public sealed partial class UserFormValidationService {
    [GeneratedRegex(@"^[A-Za-zА-Яа-яІіЇїЄєҐґ0-9_ -]{2,30}$")]
    private static partial Regex NameRegex();

    [GeneratedRegex(@"^[^@\s]+@[^@\s]+\.[^@\s]+$")]
    private static partial Regex EmailRegex();

    [GeneratedRegex(@"^\+?\d{10,13}$")]
    private static partial Regex PhoneRegex();

    public (bool IsValid, string ErrorMessage) Validate(UserProfile? profile) {
        if (profile is null) {
            return (false, "Заповніть форму профілю перед підключенням.");
        }

        string name = profile.Name?.Trim() ?? string.Empty;
        string email = profile.Email?.Trim() ?? string.Empty;
        string phone = profile.Phone?.Trim() ?? string.Empty;

        if (!NameRegex().IsMatch(name)) {
            return (false, "Ім'я має містити 2–30 символів (літери, цифри, пробіл, '_' або '-').");
        }

        if (!EmailRegex().IsMatch(email)) {
            return (false, "Некоректний формат Email (наприклад, user@example.com).");
        }

        if (!PhoneRegex().IsMatch(phone)) {
            return (false, "Телефон має містити 10–13 цифр (можна з '+' на початку, наприклад +380991234567).");
        }

        return (true, string.Empty);
    }
}
