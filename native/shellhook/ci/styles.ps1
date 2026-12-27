# Five quite different looks, each touching other parts of the model.
$script:Styles = [ordered]@{
  aurora = @{
    taskbar = @{ styled = $true; mode = 'floating'; background = @{ type = 'glass'; blur = 34; tint = '#0F1838A6' }; border = @{ color = '#FFFFFF38'; width = 1 }
                 radius = 18; margin = 10; height = 50; itemSpacing = 2; indicator = 'glow'; indicatorColor = '#6EF3C5FF'; text = '#EAF2FFFF' }
    start = @{ mode = 'styled'; background = @{ type = 'glass'; blur = 40; tint = '#0F1838CC' }; border = @{ color = '#FFFFFF24'; width = 1 }; radius = 24; text = '#EAF2FFFF' }
  }
  neon = @{
    taskbar = @{ styled = $true; mode = 'islands'; background = @{ type = 'solid'; color = '#160833F2' }; border = @{ color = '#FF3D9AFF'; width = 1.5 }
                 radius = 12; margin = 10; height = 50; indicator = 'glow'; indicatorColor = '#29E6FFFF'; text = '#FFE9FBFF' }
    start = @{ mode = 'styled'; background = @{ type = 'solid'; color = '#160833F2' }; border = @{ color = '#FF3D9AFF'; width = 1.5 }; radius = 14; text = '#FFE9FBFF' }
  }
  sunset = @{
    taskbar = @{ styled = $true; mode = 'full'; background = @{ type = 'linear'; stops = @('#FF7E5FFF', '#C850C0FF', '#4158D0FF'); angle = 90 }
                 radius = 14; indicator = 'line'; indicatorColor = '#FFFFFFFF'; text = '#FFFFFFFF'; clockFormat = "HH:mm`nddd d MMM" }
    start = @{ mode = 'styled'; background = @{ type = 'linear'; stops = @('#FF7E5FFF', '#C850C0FF', '#4158D0FF'); angle = 160 }; radius = 32; text = '#FFFFFFFF'; showRecent = $false }
  }
  bubblegum = @{
    taskbar = @{ styled = $true; mode = 'floating'; background = @{ type = 'radial'; stops = @('#FFFFFFFF', '#FFD9EEFF') }; radius = 28; margin = 12; iconSize = 28
                 indicator = 'dot'; indicatorColor = '#FF4FA3FF'; text = '#5B2145FF' }
    start = @{ mode = 'styled'; background = @{ type = 'solid'; color = '#FFD6EDFA' }; border = @{ color = '#FF4FA3FF'; width = 3 }; radius = 36; text = '#5B2145FF'; showSearch = $false }
  }
  phosphor = @{
    taskbar = @{ styled = $true; mode = 'full'; background = @{ type = 'solid'; color = '#030805F2' }; border = @{ color = '#39E67A66'; width = 1 }; height = 40; iconSize = 20
                 indicator = 'line'; indicatorColor = '#39E67AFF'; text = '#39E67AFF'; clockFormat = 'HH:mm:ss'
                 rules = @(@{ selector = 'Taskbar.TaskListButton Border#BackgroundElement'; set = @{ CornerRadius = '0' } }) }
    start = @{ mode = 'styled'; background = @{ type = 'solid'; color = '#030805F5' }; border = @{ color = '#39E67AFF'; width = 1 }; radius = 0; text = '#39E67AFF'; showUser = $false; showPower = $false }
  }
}
$script:Hidden = @{ taskbar = @{ styled = $true; mode = 'hidden' }; start = @{ mode = 'default' } }
