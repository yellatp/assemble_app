param(
  [string]$Exe = "C:\Users\prudh\Desktop\GitHub_Manager\Assemble_App\Assemble_App\assemble\target\release\assemble.exe"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms

$AE = [System.Windows.Automation.AutomationElement]
$CT = [System.Windows.Automation.ControlType]
$TS = [System.Windows.Automation.TreeScope]

function Log([string]$msg) { Write-Output ("[{0}] {1}" -f (Get-Date -Format "HH:mm:ss"), $msg) }

function Start-App {
  $p = Start-Process -FilePath $Exe -PassThru
  $hwnd = [IntPtr]::Zero
  for ($i = 0; $i -lt 60; $i++) {
    Start-Sleep -Milliseconds 500
    $p.Refresh()
    if ($p.MainWindowTitle -eq "Assemble" -and $p.MainWindowHandle -ne 0) { $hwnd = $p.MainWindowHandle; break }
  }
  if ($hwnd -eq [IntPtr]::Zero) { throw "App window 'Assemble' did not appear" }
  Log "App started PID=$($p.Id) HWND=$hwnd"
  return @{ Proc = $p; Root = $AE::FromHandle($hwnd) }
}

function Activate($app) {
  $shell = New-Object -ComObject WScript.Shell
  [void]$shell.AppActivate($app.Proc.Id)
  Start-Sleep -Milliseconds 300
}

function Find-Cond($app, $cond, [string]$what, [int]$timeoutSec = 15) {
  $deadline = (Get-Date).AddSeconds($timeoutSec)
  while ((Get-Date) -lt $deadline) {
    $el = $app.Root.FindFirst($TS::Descendants, $cond)
    if ($null -ne $el) { return $el }
    Start-Sleep -Milliseconds 400
  }
  throw "Timeout finding $what"
}

function Find-ById($app, [string]$id, [int]$timeoutSec = 15) {
  $cond = New-Object System.Windows.Automation.PropertyCondition($AE::AutomationIdProperty, $id)
  return Find-Cond $app $cond "automation id '$id'" $timeoutSec
}

function Find-ByName($app, [string]$name, $type, [int]$timeoutSec = 15) {
  $cond = New-Object System.Windows.Automation.AndCondition(
    (New-Object System.Windows.Automation.PropertyCondition($AE::NameProperty, $name)),
    (New-Object System.Windows.Automation.PropertyCondition($AE::ControlTypeProperty, $type)))
  return Find-Cond $app $cond "element '$name'" $timeoutSec
}

function Find-Text($app, [string]$name, [int]$timeoutSec = 15) {
  return Find-ByName $app $name $CT::Text $timeoutSec
}

function Click-Button($app, [string]$name) {
  $el = Find-ByName $app $name $CT::Button
  $inv = $el.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
  $inv.Invoke()
  Log "Clicked button '$name'"
  Start-Sleep -Milliseconds 600
}

function Set-Edit($app, [string]$id, [string]$value) {
  $el = Find-ById $app $id
  $vp = $el.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
  $vp.SetValue($value)
  Log "Set edit '$id' = '$value'"
  Start-Sleep -Milliseconds 300
}

function Get-EditValue($app, [string]$id) {
  $el = Find-ById $app $id
  $vp = $el.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
  return $vp.Current.Value
}

function Find-CheckBox($app, [string]$prefix) {
  $all = $app.Root.FindAll($TS::Descendants, (New-Object System.Windows.Automation.PropertyCondition($AE::ControlTypeProperty, $CT::CheckBox)))
  foreach ($el in $all) { if ($el.Current.Name.StartsWith($prefix)) { return $el } }
  throw "No checkbox starting with '$prefix'"
}

function Set-CheckBox($app, [string]$prefix, [bool]$checked) {
  $el = Find-CheckBox $app $prefix
  $tp = $el.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
  $state = $tp.Current.ToggleState
  $isOn = ($state -eq [System.Windows.Automation.ToggleState]::On)
  if ($isOn -ne $checked) { $tp.Toggle(); Start-Sleep -Milliseconds 300 }
  $el2 = Find-CheckBox $app $prefix
  $tp2 = $el2.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
  Log "Checkbox '$prefix' now $($tp2.Current.ToggleState) (want checked=$checked)"
}

function Select-ComboFirst($app, [string]$id) {
  $el = Find-ById $app $id
  $el.SetFocus()
  Start-Sleep -Milliseconds 300
  [System.Windows.Forms.SendKeys]::SendWait("{HOME}")
  Start-Sleep -Milliseconds 300
  Log "Combo '$id' focused and first option selected via keyboard"
}

function Get-Tabs($app) {
  return $app.Root.FindAll($TS::Descendants, (New-Object System.Windows.Automation.PropertyCondition($AE::ControlTypeProperty, $CT::TabItem)))
}

function Assert-Tab($app, [string]$name, [bool]$selected) {
  $deadline = (Get-Date).AddSeconds(15)
  while ((Get-Date) -lt $deadline) {
    $tabs = Get-Tabs $app
    foreach ($t in $tabs) {
      if ($t.Current.Name -eq $name) {
        $sp = $t.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern)
        if ($sp.Current.IsSelected -eq $selected) { Log "Tab '$name' selected=$selected OK"; return }
      }
    }
    Start-Sleep -Milliseconds 400
  }
  throw "Tab '$name' with selected=$selected not found"
}

function Click-Tab($app, [string]$name) {
  $tabs = Get-Tabs $app
  foreach ($t in $tabs) {
    if ($t.Current.Name -eq $name) {
      $sp = $t.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern)
      $sp.Select()
      Log "Clicked tab '$name'"
      Start-Sleep -Milliseconds 600
      return
    }
  }
  throw "Tab '$name' not found"
}

function Remove-TargetViaRow($app, [string]$label) {
  $rows = $app.Root.FindAll($TS::Descendants, (New-Object System.Windows.Automation.PropertyCondition($AE::ControlTypeProperty, $CT::ListItem)))
  $node = $null
  foreach ($row in $rows) { if ($row.Current.Name.StartsWith($label)) { $node = $row; break } }
  if ($null -eq $node) { throw "No list row for '$label'" }
  $nameCond = New-Object System.Windows.Automation.PropertyCondition($AE::NameProperty, "Remove")
  $typeCond = New-Object System.Windows.Automation.PropertyCondition($AE::ControlTypeProperty, $CT::Button)
  $btnCond = New-Object System.Windows.Automation.AndCondition($nameCond, $typeCond)
  $btn = $node.FindFirst($TS::Descendants, $btnCond)
  if ($null -eq $btn) { throw "No Remove button in row '$label'" }
  $btn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
  Log "Clicked Remove in row '$label'"
  Start-Sleep -Milliseconds 500
}

$app = $null
try {
  Log "=== N3 live proof: fresh first launch ==="
  $app = Start-App
  Activate $app

  Find-Text $app "Welcome to Assemble" | Out-Null
  Find-Text $app "Everything you do here stays on this computer." | Out-Null
  Log "STEP 1 OK: Welcome screen with privacy promise"
  Click-Button $app "Continue"

  Find-Text $app "A little about you" | Out-Null
  Set-Edit $app "onboarding-profile-name" "Maya N3"
  Log "STEP 2 OK: Profile fields present, name set"
  Click-Button $app "Continue"

  Find-Text $app "Your first target" | Out-Null
  Select-ComboFirst $app "onboarding-target-specialization"
  Select-ComboFirst $app "onboarding-target-band"
  Set-CheckBox $app "Banking" $true
  Log "STEP 3 OK: role selected via keyboard, Entry band, Banking primary"
  Click-Button $app "Continue"

  Find-Text $app "You're all set" | Out-Null
  Log "STEP 4 OK: Finish screen"
  Click-Button $app "Go to Home"

  Assert-Tab $app "Backend Engineer + Banking" $true
  Log "STEP 5 OK: first target active in top bar"

  Click-Button $app "Profile"
  $name = Get-EditValue $app "profile-name"
  if ($name -ne "Maya N3") { throw "Profile name not persisted in screen: '$name'" }
  Log "STEP 6 OK: Profile page shows saved name"

  Set-CheckBox $app "Healthcare" $true
  Click-Button $app "Add target"
  Assert-Tab $app "Backend Engineer + Healthcare" $false
  Log "STEP 7 OK: second target (Backend + Healthcare) added"

  Set-CheckBox $app "Healthcare" $false
  Set-CheckBox $app "Banking" $true
  Click-Button $app "Add target"
  Find-Text $app "You already have this target." | Out-Null
  Log "STEP 8 OK: duplicate target rejected with exact message"

  Click-Tab $app "Backend Engineer + Healthcare"
  Assert-Tab $app "Backend Engineer + Healthcare" $true
  Assert-Tab $app "Backend Engineer + Banking" $false
  Click-Tab $app "Backend Engineer + Banking"
  Assert-Tab $app "Backend Engineer + Banking" $true
  Log "STEP 9 OK: two targets switch from the top bar"

  Remove-TargetViaRow $app "Backend Engineer + Healthcare"
  Click-Button $app "Remove target"
  $deadline = (Get-Date).AddSeconds(10)
  $gone = $false
  while ((Get-Date) -lt $deadline) {
    $tabs = Get-Tabs $app
    $names = @($tabs | ForEach-Object { $_.Current.Name })
    if ($names -notcontains "Backend Engineer + Healthcare") { $gone = $true; break }
    Start-Sleep -Milliseconds 400
  }
  if (-not $gone) { throw "Archived target still visible in top bar" }
  Log "STEP 10 OK: remove-with-confirmation archives target"

  Log "=== Restart persistence ==="
  $pid2 = $app.Proc.Id
  Stop-Process -Id $pid2 -Force
  Start-Sleep -Seconds 2
  $app = Start-App
  Activate $app
  Assert-Tab $app "Backend Engineer + Banking" $true
  Click-Button $app "Profile"
  $name2 = Get-EditValue $app "profile-name"
  if ($name2 -ne "Maya N3") { throw "Profile lost after restart: '$name2'" }
  Log "STEP 11 OK: profile and target survive restart; no onboarding shown"

  Stop-Process -Id $app.Proc.Id -Force
  Log "=== N3 LIVE PROOF: ALL STEPS PASSED ==="
  exit 0
} catch {
  Log "PROOF FAILED: $($_.Exception.Message)"
  if ($null -ne $app -and $null -ne $app.Proc) {
    try { Stop-Process -Id $app.Proc.Id -Force -ErrorAction SilentlyContinue } catch {}
  }
  exit 1
}