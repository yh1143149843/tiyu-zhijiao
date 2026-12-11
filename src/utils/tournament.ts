import { BracketsManager } from "brackets-manager";
import { InMemoryDatabase } from "brackets-memory-db";

export type CompetitionFormat = "single" | "double" | "knockout" | "custom";
export interface Match {
  id: number;
  round: string;
  home: string;
  away: string;
  time: string;
  venue: string;
}

export function parseTeamNames(input: string) {
  return input.split(/[\r\n\t、，,；;]+/).map(team => team.trim()).filter(Boolean);
}

export async function generateMatches(teams: string[], format: Exclude<CompetitionFormat, "custom">, groups = 1): Promise<Match[]> {
  if (teams.length < 2) throw new Error("请至少输入两支队伍，可用顿号、逗号或换行分隔");
  const duplicate = teams.find((team, index) => teams.indexOf(team) !== index);
  if (duplicate) throw new Error(`队名重复：${duplicate}`);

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
