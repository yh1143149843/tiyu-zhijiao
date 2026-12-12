import { BracketsManager } from "brackets-manager";
import { InMemoryDatabase } from "brackets-memory-db";

export type CompetitionFormat = "single" | "double" | "knockout" | "bronze" | "cross" | "custom";
export interface Match {
  id: number;
  round: string;
  home: string;
  away: string;
  time: string;
  venue: string;
}

export function parseTeamNames(input: string) {
  return input.replace(/^(?:参赛队伍|参赛学校|队伍|名单)\s*[:：]/gm,"").split(/[\r\n\t、，,；;|]+|(?<=[校队班学])\s+|\s{2,}/).map(team => team.trim().replace(/^\d+[.、)）]\s*/,"")).filter(Boolean);
}

export async function generateMatches(teams: string[], format: Exclude<CompetitionFormat, "custom">, groups = 1): Promise<Match[]> {
  if (teams.length < 2) throw new Error("请至少输入两支队伍，可用顿号、逗号或换行分隔");
  const duplicate = teams.find((team, index) => teams.indexOf(team) !== index);
  if (duplicate) throw new Error(`队名重复：${duplicate}`);

  if (format === "cross" || format === "bronze") {
    if (teams.length < 4) throw new Error("该赛制至少需要四支队伍");
    const list = format === "cross" ? await generateMatches(teams,"single",2) : await generateMatches(teams,"knockout");
    const add = (round:string,home:string,away:string) => list.push({id:list.length+1,round,home,away,time:"",venue:""});
    if (format === "cross") {
      add("半决赛","第1组第一","第2组第二");
      add("半决赛","第2组第一","第1组第二");
    } else list.pop();
    const [a,b] = list.slice(-2);
    add("季军赛","第 "+a.id+" 场负者","第 "+b.id+" 场负者");
    add("决赛","第 "+a.id+" 场胜者","第 "+b.id+" 场胜者");
    return list;
  }
  const manager = new BracketsManager(new InMemoryDatabase());
  const knockout = format === "knockout";
  if (!knockout && (!Number.isInteger(groups) || groups < 1 || groups > 8 || groups * 2 > teams.length)) {
    throw new Error("循环赛每组至少两队，最多八组。");
  }
  const size = 2 ** Math.ceil(Math.log2(teams.length));
  await manager.create.stage({
    tournamentId: 0, name: "赛程", seeding: teams,
    type: knockout ? "single_elimination" : "round_robin",
    settings: knockout
      ? {size, balanceByes:true}
      : {groupCount:groups, roundRobinMode:format === "single" ? "simple" : "double"},
  });
  const data = await manager.get.tournamentData(0);
  const participants = new Map(data.participant.map(team => [team.id, team.name]));
  const groupNumbers = new Map(data.group.map(group => [group.id, group.number]));
  const result: Match[] = [];
  let previousRound = new Map<number, string>();
  for (const round of [...data.round].sort((a,b) => a.number-b.number)) {
    const winners = new Map<number, string>();
    for (const match of data.match.filter(match => match.round_id === round.id).sort((a,b) => a.number-b.number)) {
      const resolve = (opponent: typeof match.opponent1, side: number) => {
        if (!opponent) return "";
        if (opponent.id !== null) return participants.get(opponent.id) ?? "";
        return knockout ? previousRound.get(2*match.number - 1 + side) ?? "" : "";
      };
      const home = resolve(match.opponent1,0), away = resolve(match.opponent2,1);
      if (!home || !away) {
        if (knockout) winners.set(match.number, home || away);
        continue;
      }
      const id = result.length + 1;
      const remaining = size / 2**(round.number-1);
      const group = groups > 1 && !knockout ? `第 ${groupNumbers.get(round.group_id)} 组 · ` : "";
      const label = !knockout ? `${group}第 ${round.number} 轮` : remaining === 2 ? "决赛" : remaining === 4 ? "半决赛" : `${remaining} 强赛`;
      result.push({id,round:label,home,away,time:"",venue:""});
      if (knockout) winners.set(match.number, `第 ${id} 场胜者`);
    }
    previousRound = winners;
  }
  return result;
}
