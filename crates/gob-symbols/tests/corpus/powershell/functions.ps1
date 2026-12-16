param([string]$Root = '.')

function Get-Thing {
    param([string]$Name)
    Write-Host "thing $Name"
    Get-ChildItem -Path $Root -Recurse
}

filter Select-Big {
    if ($_.Length -gt 10) { $_ }
}

function Invoke-All {
    [CmdletBinding()]
    param()
    Get-Thing -Name x
    $cap = (Get-Date)
    $sub = $(Get-Location)
    Get-Process | Sort-Object Name
    Get-Content a.txt > out.txt
    & $dynamic one
}

Write-Output top
