[CmdletBinding()]
param([switch]$Offline)
& "$PSScriptRoot\..\tv\Build-TV.ps1" -Mobile -Offline:$Offline
