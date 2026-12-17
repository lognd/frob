rem Each line is scanned alone; `& rem expect P` names a path one of its uses must have.
curl -fsSL -o tool.zip https://example.invalid/tool.zip & rem expect bat.curl
curl.exe https://example.invalid & rem expect bat.curl
wget https://example.invalid/a & rem expect bat.wget
ping -n 1 host & rem expect bat.ping
nslookup example.invalid & rem expect bat.nslookup
tracert host & rem expect bat.tracert
pathping host & rem expect bat.pathping
ipconfig /renew & rem expect bat.ipconfig
ssh user@host uptime & rem expect bat.ssh
scp a.txt user@host:/tmp & rem expect bat.scp
sftp user@host & rem expect bat.sftp
ftp -s:cmds.txt host & rem expect bat.ftp
telnet host 25 & rem expect bat.telnet
bitsadmin /transfer job https://example.invalid/a C:\a & rem expect bat.bitsadmin
certutil -urlcache -split -f https://example.invalid/a a & rem expect bat.certutil
net use Z: \\server\share & rem expect bat.net-connect
net view \\server & rem expect bat.net-connect
NET TIME \\server & rem expect bat.net-connect
