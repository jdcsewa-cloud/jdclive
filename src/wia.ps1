param([ValidateSet('list','scan')][string]$Mode, [string]$OutputPath)
$ErrorActionPreference = 'Stop'
try {
    if ($Mode -eq 'list') {
        $manager = New-Object -ComObject WIA.DeviceManager
        $found = 0
        foreach ($device in $manager.DeviceInfos) {
            if ($device.Type -eq 1) {
                $found++
                $name = $device.Properties.Item('Name').Value
                Write-Output ([string]$name)
            }
        }
        if ($found -eq 0) { Write-Output 'No WIA scanners detected' }
    } else {
        if ([string]::IsNullOrWhiteSpace($OutputPath)) { throw 'Missing output path' }
        $dialog = New-Object -ComObject WIA.CommonDialog
        $image = $dialog.ShowAcquireImage(1,0,0,'{00000000-0000-0000-0000-000000000000}',$true,$true,$false)
        if ($null -eq $image) { Write-Output 'CANCELLED'; exit 0 }
        $image.SaveFile($OutputPath)
        Write-Output 'OK'
    }
} catch {
    Write-Error $_.Exception.Message
    exit 1
}
