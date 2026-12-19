.PHONY: build server client win

build:
	dotnet build NetChat.slnx

server:
	dotnet run --project NetChatServer

client:
	dotnet run --project NetChatClient

win:
	dotnet publish NetChatClient -c Release -r win-x64 --self-contained false -o ./publish/win-x64/NetChatClient
	dotnet publish NetChatServer -c Release -r win-x64 --self-contained false -o ./publish/win-x64/NetChatServer
