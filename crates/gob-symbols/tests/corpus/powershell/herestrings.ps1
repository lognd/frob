function Show-Text {
    $a = @"
function Fake-Expandable { Remove-Item secret }
"@
    $b = @'
Remove-Item literal
'@
    Write-Output $a
}
