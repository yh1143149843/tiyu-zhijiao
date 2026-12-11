$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$source = @"
using System;
using System.Collections.Generic;
using System.Speech.Synthesis;
using System.Speech.AudioFormat;
using System.Security;

public static class TiyuAvatarVoice {
    public static List<double[]> Render(string text, string style, string output) {
        var cues = new List<double[]>();
        using (var voice = new SpeechSynthesizer()) {
            voice.SelectVoiceByHints(VoiceGender.NotSet, VoiceAge.NotSet, 0, new System.Globalization.CultureInfo("zh-CN"));
            string pitch = style == "boy" ? "+26%" : style == "older" ? "-18%" : "-9%";
            string rate = style == "boy" ? "+12%" : style == "older" ? "-24%" : "+0%";
            voice.SetOutputToWaveFile(output, new SpeechAudioFormatInfo(16000, AudioBitsPerSample.Sixteen, AudioChannel.Mono));
            voice.VisemeReached += (sender, e) => {
                lock (cues) cues.Add(new double[] { e.AudioPosition.TotalSeconds, e.Viseme });
            };
            voice.SpeakSsml("<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='zh-CN'><prosody pitch='" +
                pitch + "' rate='" + rate + "'>" + SecurityElement.Escape(text) + "</prosody></speak>");
            voice.SetOutputToNull();
        }
        cues.Sort((left, right) => left[0].CompareTo(right[0]));
        return cues;
    }
}
"@
Add-Type -TypeDefinition $source -ReferencedAssemblies ([System.Speech.Synthesis.SpeechSynthesizer].Assembly.Location)
$cues = [TiyuAvatarVoice]::Render([IO.File]::ReadAllText($env:TIYU_AVATAR_TEXT), $env:TIYU_AVATAR_STYLE, $env:TIYU_AVATAR_WAV)
ConvertTo-Json -Compress -Depth 4 -InputObject @{ cues = $cues }
