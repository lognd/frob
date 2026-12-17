# Each line is scanned alone; `# expect P` names a path its uses must include.
iex $s # expect ps.Invoke-Expression
IEX $s # expect ps.Invoke-Expression
icm -ScriptBlock $sb # expect ps.Invoke-Command
curl http://x # expect ps.Invoke-WebRequest
wget http://x # expect ps.Invoke-WebRequest
iwr http://x # expect ps.Invoke-WebRequest
irm http://x # expect ps.Invoke-RestMethod
ni f # expect ps.New-Item
mkdir d # expect ps.New-Item
rm f # expect ps.Remove-Item
del f # expect ps.Remove-Item
ri f # expect ps.Remove-Item
erase f # expect ps.Remove-Item
cat f # expect ps.Get-Content
gc f # expect ps.Get-Content
type f # expect ps.Get-Content
ls # expect ps.Get-ChildItem
dir # expect ps.Get-ChildItem
gci # expect ps.Get-ChildItem
sc f 1 # expect ps.Set-Content
ac f 1 # expect ps.Add-Content
cp a b # expect ps.Copy-Item
mv a b # expect ps.Move-Item
start notepad # expect ps.Start-Process
saps notepad # expect ps.Start-Process
cd C:/x # expect ps.Set-Location
remove-ITEM f # expect ps.Remove-Item
Microsoft.PowerShell.Utility\Invoke-Expression $s # expect ps.Invoke-Expression
Set-Alias zap Remove-Item; zap f # expect ps.Remove-Item
New-Alias -Name fetch -Value iwr; fetch http://x # expect ps.Invoke-WebRequest
