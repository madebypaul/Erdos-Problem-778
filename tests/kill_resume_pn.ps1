# Kill-and-resume test for the job-tree search (race game, 9 points). Run from the clique9 folder:
#   powershell -ExecutionPolicy Bypass -File tests\kill_resume_pn.ps1
# 1) runs the 9-point race game start to finish (reference answer)
# 2) starts it again saving every second, waits for the first save, kills the program mid-run
# 3) starts it a third time: it must pick up the save and give the same answer
# 4) stop-file check: a fourth run is asked to stop with a STOP file, then resumed
$exe = "solver\target\release\clique9.exe"
$ref = "runs\killtest-pn9-ref"
$dir = "runs\killtest-pn9"
$dir2 = "runs\killtest-pn9-stop"
Remove-Item -Recurse -Force $ref, $dir, $dir2 -ErrorAction SilentlyContinue
$common = "24 6 3000 0.1 500 500 2 1 1 2 1"

$a = & $exe race-pn 9 $ref 24 6 3000 0.1 500 500 2 1 1 2 1 2>$null
"REFERENCE  : $a"

$p = Start-Process -FilePath $exe -ArgumentList "race-pn 9 $dir $common" -PassThru -WindowStyle Hidden
$t = [Diagnostics.Stopwatch]::StartNew()
while (-not (Test-Path "$dir\tree.bin") -and $t.ElapsedMilliseconds -lt 20000) { Start-Sleep -Milliseconds 10 }
Start-Sleep -Milliseconds 300
Stop-Process -Id $p.Id -Force
$p.WaitForExit()
$st = Get-Content "$dir\status.txt"
$killedMidRun = $st -match "state=running"
"KILLED     : after $($t.ElapsedMilliseconds) ms; save file = $((Get-Item "$dir\tree.bin").Length) bytes"
"STATUS LINE: $st"

$b = & $exe race-pn 9 $dir 24 6 3000 0.1 500 500 2 1 1 2 1 2>&1 | ForEach-Object { "$_" }
"RESUMED    : $($b -join ' / ')"
$resumed = ($b -join ' ') -match "resuming:"

$p = Start-Process -FilePath $exe -ArgumentList "race-pn 9 $dir2 $common" -PassThru -WindowStyle Hidden
Start-Sleep -Milliseconds 1500
New-Item -ItemType File "$dir2\STOP" | Out-Null
$stoppedInTime = $p.WaitForExit(10000)
$st2 = Get-Content "$dir2\status.txt"
"STOP FILE  : exited by itself = $stoppedInTime; $st2"
$c = & $exe race-pn 9 $dir2 24 6 3000 0.1 500 500 2 1 1 2 1 2>$null
"RESUMED 2  : $c"

$ra = ($a -split "  ")[0]; $rb = (($b | Select-Object -Last 1) -split "  ")[0]; $rc = ($c -split "  ")[0]
if (-not $killedMidRun) { "KILL-AND-RESUME TEST (job tree): INVALID (the run finished before it was killed; rerun)" }
elseif ($resumed -and $ra -eq $rb -and $ra -eq $rc -and $stoppedInTime -and $ra -match "BOB wins") { "KILL-AND-RESUME TEST (job tree): PASS (same answer three times: $ra)" }
else { "KILL-AND-RESUME TEST (job tree): FAIL ($ra | $rb | $rc | resumed=$resumed stop=$stoppedInTime)" }
