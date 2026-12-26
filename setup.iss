[Setup]
AppName=Random Cartoons
AppVersion=1.0
DefaultDirName=C:\RandomCartoons
DefaultGroupName=Random Cartoons
OutputDir=Output
OutputBaseFilename=RandomCartoonsInstaller
Compression=lzma
SolidCompression=yes
PrivilegesRequired=admin

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "dist\RandomCartoons.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "dist\CheckVideos.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "dist\ffprobe.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "config.yaml"; DestDir: "{app}"; Flags: ignoreversion
Source: ".env"; DestDir: "{app}"; Flags: ignoreversion
Source: "readme.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "platform-tools\*"; DestDir: "{app}\platform-tools"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Random Cartoons"; Filename: "{app}\RandomCartoons.exe"
Name: "{commondesktop}\Random Cartoons"; Filename: "{app}\RandomCartoons.exe"; Tasks: desktopicon
