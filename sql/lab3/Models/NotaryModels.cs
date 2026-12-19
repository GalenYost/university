namespace lab3.Models;

public class ClientModel {
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string ClientType { get; set; } = "Фізична особа";
    public string TaxId { get; set; } = "";
    public string Activity { get; set; } = "";
    public string Address { get; set; } = "";
    public string Phone { get; set; } = "";

    public override string ToString() => $"{Name} ({TaxId})";
}

public class NotaryModel {
    public string Id { get; set; } = "";
    public string FullName { get; set; } = "";
    public string LicenseNumber { get; set; } = "";
    public string Specialization { get; set; } = "";
    public string Phone { get; set; } = "";
    public string Status { get; set; } = "Активний";

    public override string ToString() => $"{FullName} [{LicenseNumber}]";
}

public class ServiceModel {
    public string Id { get; set; } = "";
    public string Title { get; set; } = "";
    public string Category { get; set; } = "";
    public decimal BasePrice { get; set; }
    public string Description { get; set; } = "";

    public override string ToString() => $"{Title} ({BasePrice} грн)";
}

public class DealModel {
    public string Id { get; set; } = "";
    public string ClientId { get; set; } = "";
    public string ClientName { get; set; } = "";
    public string ServiceId { get; set; } = "";
    public string ServiceTitle { get; set; } = "";
    public string NotaryId { get; set; } = "";
    public string NotaryName { get; set; } = "";
    public decimal Amount { get; set; }
    public decimal Commission { get; set; }
    public string Status { get; set; } = "Прийнято в роботу";
    public string CreatedAt { get; set; } = "";
    public string Description { get; set; } = "";
}

public class QueryRow {
    public string Col1 { get; set; } = "";
    public string Col2 { get; set; } = "";
    public string Col3 { get; set; } = "";
    public string Col4 { get; set; } = "";
    public string Col5 { get; set; } = "";
    public string Col6 { get; set; } = "";
}
