function Outer {
    function Inner { Write-Host inner }
    Get-ChildItem | ForEach-Object {
        Write-Host $_.Name
        if ($_.PSIsContainer) { Get-Item $_ }
    }
    Invoke-Command -ScriptBlock { Get-Date }
    Inner
}
