<#
.SYNOPSIS
    function Fake-InBlock { Remove-Item nothing }
#>
# function Fake-InLine { Remove-Item nothing }
function Real-One {
    <# Remove-Item inline block #> Write-Host 'a # not a comment'
    Write-Host "b" # trailing Remove-Item
}
