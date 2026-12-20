# Kill-and-resume test on 8 points (full game). Run from the clique9 folder:
#   powershell -ExecutionPolicy Bypass -File tests\kill_resume.ps1
# 1) runs the 8-point game start to finish (reference answer)
# 2) starts it again, waits for the first save, kills the program mid-run
# 3) starts it a third time: it must pick up the save and give the same answer
$exe = "solver\target\release\clique9.exe"
$ref = "runs\killtest8-ref"
$dir = "runs\killtest8"
Remove-Item -Recurse -Force $ref, $dir -ErrorAction SilentlyContinue

$a = & $exe run full 8 25 0.2 $ref
"REFERENCE  : $a"

$p = Start-Process -FilePath $exe -ArgumentList "run full 8 25 0.2 $dir" -PassThru -WindowStyle Hidden
$t = [Diagnostics.Stopwatch]::StartNew()
while (-not (Test-Path "$dir\checkpoint-full-8.bin") -and $t.ElapsedMilliseconds -lt 5000) { Start-Sleep -Milliseconds 10 }
Start-Sleep -Milliseconds 250
Stop-Process -Id $p.Id -Force
$p.WaitForExit()
$killedMidRun = -not (Test-Path "$dir\result-full-8.txt")
$ckBytes = (Get-Item "$dir\checkpoint-full-8.bin").Length
"KILLED     : after $($t.ElapsedMilliseconds) ms; finished before the kill = $(-not $killedMidRun); save file = $ckBytes bytes"
"STATUS LINE: $(Get-Content "$dir\status.txt")"

$b = & $exe run full 8 25 0.2 $dir
"RESUMED    : $($b -join ' / ')"

$r1 = Get-Content "$ref\result-full-8.txt"
$r2 = Get-Content "$dir\result-full-8.txt"
if ($killedMidRun -and $r1 -eq $r2) { "KILL-AND-RESUME TEST: PASS (same answer: $r2)" }
elseif (-not $killedMidRun) { "KILL-AND-RESUME TEST: INVALID (the run finished before it was killed; rerun)" }
else { "KILL-AND-RESUME TEST: FAIL ($r1 vs $r2)" }
