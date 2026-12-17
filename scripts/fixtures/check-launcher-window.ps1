param(
    [Parameter(Mandatory)][uint32] $LauncherProcessId,
    [switch] $Move
)

$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class LauncherTestWindow {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect {
        public int Left, Top, Right, Bottom;
    }

    private delegate bool EnumWindowsCallback(IntPtr window, IntPtr data);

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsCallback callback, IntPtr data);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetClassName(IntPtr window, StringBuilder className, int size);

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr window);

    [DllImport("user32.dll")]
    public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr window, out Rect rect);

    public static IntPtr Find(uint processId) {
        IntPtr result = IntPtr.Zero;
        EnumWindows((window, data) => {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner != processId) return true;
            var className = new StringBuilder(64);
            GetClassName(window, className, className.Capacity);
            if (!String.Equals(className.ToString(), "Tauri Window", StringComparison.Ordinal)) return true;
            result = window;
            return false;
        }, IntPtr.Zero);
        return result;
    }
}
'@

$window = [LauncherTestWindow]::Find($LauncherProcessId)
if ($window -eq [IntPtr]::Zero) { throw "Could not find the test launcher window for process $LauncherProcessId." }

if ([LauncherTestWindow]::IsWindowVisible($window)) { throw 'The runtime test launcher window is visible.' }

# Preserve size, stacking order, and activation while moving the hidden window for the handoff test.
$positionOnly = 0x0001 -bor 0x0004 -bor 0x0010
if ($Move -and ![LauncherTestWindow]::SetWindowPos($window, [IntPtr]::Zero, 150, 220, 0, 0, $positionOnly)) {
    throw 'Could not move the hidden test launcher window.'
}
$rect = New-Object LauncherTestWindow+Rect
if (![LauncherTestWindow]::GetWindowRect($window, [ref]$rect)) { throw 'Could not read the hidden test launcher window position.' }
@{ x = $rect.Left; y = $rect.Top } | ConvertTo-Json -Compress
