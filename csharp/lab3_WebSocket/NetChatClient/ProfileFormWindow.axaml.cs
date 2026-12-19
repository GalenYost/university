using Avalonia.Controls;
using Avalonia.Interactivity;
using NetChatClient.Services;
using NetChatShared;

namespace NetChatClient;

public partial class ProfileFormWindow : Window {
    private readonly UserFormValidationService _validator;

    public UserProfile? ResultProfile { get; private set; }

    public ProfileFormWindow() : this(new UserFormValidationService(), null) { }

    public ProfileFormWindow(UserFormValidationService validator, UserProfile? initialProfile) {
        InitializeComponent();
        _validator = validator;

        if (initialProfile is not null) {
            TxtFormName.Text = initialProfile.Name;
            TxtFormEmail.Text = initialProfile.Email;
            TxtFormPhone.Text = initialProfile.Phone;
        }
    }

    private void BtnSave_Click(object? sender, RoutedEventArgs e) {
        var candidate = new UserProfile(
            (TxtFormName.Text ?? string.Empty).Trim(),
            (TxtFormEmail.Text ?? string.Empty).Trim(),
            (TxtFormPhone.Text ?? string.Empty).Trim());

        var (isValid, error) = _validator.Validate(candidate);
        if (!isValid) {
            TxtValidationError.Text = error;
            TxtValidationError.IsVisible = true;
            return;
        }

        ResultProfile = candidate;
        Close(true);
    }

    private void BtnCancel_Click(object? sender, RoutedEventArgs e) {
        Close(false);
    }
}
