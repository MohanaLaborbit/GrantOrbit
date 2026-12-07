// Local suggestions only. The user reviews the short public query before network use.
export function suggestCallQuery(text:string,name=""):string {
  const us=text.match(/https:\/\/(?:www\.)?grants\.gov\/search-results-detail\/(\d+)/i);
  if(us)return us[1];
  const eu=text.match(/https:\/\/ec\.europa\.eu\/[^\s<>"']*topic-details\/([a-z0-9-]+)/i);
  if(eu)return eu[1].toUpperCase();
  const identifier=text.match(/\b(?:HORIZON|ERC|MSCA|DIGITAL|LIFE|ERASMUS|CREA|CERV|EIC|PAR|PA|RFA|FOA|NOFO)-[A-Z0-9][A-Z0-9-]{5,100}\b/i);
  if(identifier)return identifier[0];
  return (text.split(/\r?\n/).map(s=>s.trim()).find(s=>s.length>=8&&s.length<=200)??name.replace(/\.[^.]+$/,"").replaceAll("_"," ")).slice(0,200);
}
