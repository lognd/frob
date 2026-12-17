rem Each line is scanned alone; `& rem opaque R` names a reason one of its
rem unbounded-effect/opaque-value uses must contain.
frobnicate --all & rem opaque does not map
notepad readme.txt & rem opaque does not map
wmic process call create calc & rem opaque does not map
%TOOL% build & rem opaque built at run time
"%TOOL%" build & rem opaque built at run time
!TOOL! build & rem opaque delayed expansion in command position
%1 & rem opaque built at run time
call %TARGET% & rem opaque built at run time
call set X=%%Y%% & rem opaque re-expands
for %%c in (a b) do %%c & rem opaque built at run time
start "" %PROG% & rem opaque start of a program built at run time
reg %OP% HKLM\x & rem opaque reg subcommand
reg frob HKLM\x & rem opaque reg subcommand
net %SUB% & rem opaque net subcommand
net frob & rem opaque net subcommand
date 01-01-2030 & rem opaque system clock
time 12:00 & rem opaque system clock
if exist x & rem opaque an if with no command
if a b c & rem opaque cannot read
( del x & rem opaque never closed
for %%a in (x) echo & rem opaque no do
for %%a do echo & rem opaque no in
