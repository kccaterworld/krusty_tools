#!/usr/bin/python3
print("Content-Type: text/html\n\n")

#imports
import random
import os
import sys
#import cgitb
#cgitb.enable()
#os.chmod("../pokemon", 0o606)
#os.chmod("HTML/", 0o606)
#os.chmod("CSS/", 0o606)
#os.chmod("img", 0o606)
#os.chmod("img/front", 0o606)
#os.chmod("img/back", 0o606)

path="http://marge.stuy.edu/~kcater70/pokemon"
#HTML skeleton
indent = "    "
lineBreak = "\n<br>"
newLine = '''
'''
pageMultiline = '''
<!DOCTYPE html>
<html>
  <head>
    _HEAD_
  </head>
  <body>
    _NAVBAR_
    _BODY_
  </body>
</html>'''

types = {

    }
newWordList = []
typesStr = ""




def giveFilePerms(fileName):
    os.chmod(fileName, 0o606)


#buildPokeNavBar()
def buildPokeNavBar():
    return '''<div class="navbar">
	<!-- Navbar -->
	<nav>
	    <ol>
	        <!-- Home page -->
            <li id="navbarHome" class="navbarHomeItem"><a href="../index.html" id="homeLink">krusty_tools Home</a></li>
	        <li id="navbarHome" class="navbarHomeItem"><a href="../makePokedex.py" id="homeLink">PokeDex Home</a></li>
	        <!-- Dropdown menu for types pages -->
            <li id="navbarPagesDropdown" class="navbarItem">Types
                <ul>
                    <!-- Type pages -->
                    <li style="border-radius: 0px 15px 0px 0px;"><a href="bug.html" class="pagesLink">Bug Types</a></li>
                    <li><a href="dragon.html" class="pagesLink">Dragon Types</a></li>
                    <li><a href="electric.html" class="pagesLink">Electric Types</a></li>
                    <li><a href="fairy.html" class="pagesLink">Fairy Types</a></li>
                    <li><a href="fighting.html" class="pagesLink">Fighting Types</a></li>
                    <li><a href="fire.html" class="pagesLink">Fire Types</a></li>
                    <li><a href="flying.html" class="pagesLink">Flying Types</a></li>
                    <li><a href="ghost.html" class="pagesLink">Ghost Types</a></li>
                    <li><a href="grass.html" class="pagesLink">Grass Types</a></li>
                    <li><a href="ground.html" class="pagesLink">Ground Types</a></li>
                    <li><a href="ice.html" class="pagesLink">Ice Types</a></li>
                    <li><a href="normal.html" class="pagesLink">Normal Types</a></li>
                    <li><a href="poison.html" class="pagesLink">Poison Types</a></li>
                    <li><a href="psychic.html" class="pagesLink">Psychic Types</a></li>
                    <li><a href="rock.html" class="pagesLink">Rock Types</a></li>
                    <li><a href="steel.html" class="pagesLink">Steel Types</a></li>
                    <li style="padding-bottom: 5px; border-radius: 0px 0px 15px 15px;"><a href="water.html" class="pagesLink">Water Types</a></li>
                </ul>
            </li>
            <li class="navbarBigItem"><a href="../pokemon/allpokemon.html">All Pokemon</a></li>
            <li class="navbarItem"><a href="../pokemon/top10.html">My Top 10</a></li>
	    </ol>
	</nav>'''

def buildHomeNavBar():
    return '''<div class="navbar">
	<!-- Navbar -->
	<nav>
	    <ol>
	        <!-- Home page -->
	        <li id="navbarHome" class="navbarHomeItem"><a href="../index.html" id="homeLink">krusty_tools Home</a></li>
	        <!-- Dropdown menu for types pages -->
            <li id="navbarPagesDropdown" class="navbarItem">Types
                <ul>
                    <!-- Type pages -->
                    <li style="border-radius: 15px 15px 0px 0px;"><a href="pokemon/bug.html" class="pagesLink">Bug Types</a></li>
                    <li><a href="pokemon/dragon.html" class="pagesLink">Dragon Types</a></li>
                    <li><a href="pokemon/electric.html" class="pagesLink">Electric Types</a></li>
                    <li><a href="pokemon/fairy.html" class="pagesLink">Fairy Types</a></li>
                    <li><a href="pokemon/fighting.html" class="pagesLink">Fighting Types</a></li>
                    <li><a href="pokemon/fire.html" class="pagesLink">Fire Types</a></li>
                    <li><a href="pokemon/flying.html" class="pagesLink">Flying Types</a></li>
                    <li><a href="pokemon/ghost.html" class="pagesLink">Ghost Types</a></li>
                    <li><a href="pokemon/grass.html" class="pagesLink">Grass Types</a></li>
                    <li><a href="pokemon/ground.html" class="pagesLink">Ground Types</a></li>
                    <li><a href="pokemon/ice.html" class="pagesLink">Ice Types</a></li>
                    <li><a href="pokemon/normal.html" class="pagesLink">Normal Types</a></li>
                    <li><a href="pokemon/poison.html" class="pagesLink">Poison Types</a></li>
                    <li><a href="pokemon/psychic.html" class="pagesLink">Psychic Types</a></li>
                    <li><a href="pokemon/rock.html" class="pagesLink">Rock Types</a></li>
                    <li><a href="pokemon/steel.html" class="pagesLink">Steel Types</a></li>
                    <li style="padding-bottom: 5px; border-radius: 0px 0px 15px 15px;"><a href="pokemon/water.html" class="pagesLink">Water Types</a></li>
                </ul>
            </li>
            <li class="navbarBigItem"><a href="pokemon/allpokemon.html">All Pokemon</a></li>
            <li class="navbarItem"><a href="pokemon/top10.html">My Top 10</a></li>
	    </ol>
	</nav>'''

def buildLink(ref: str,content: str,newTab: bool = False, styles: str = "", id: str = ""):
    if newTab == True:
        nT = '''target="_blank"'''
    elif newTab == False:
        nT = ''''''
    else:
        nT = ''''''
    return f'''<a id=f"{id}" href="{ref}" {nT} style="left: 0;" style="{styles}"> {content} </a>'''

#buildTable(caption,header,body,footer) -> string
#caption -> string
#header -> list of lists
#body -> list of lists
#footer -> list of lists
#Creates HTML table with caption Caption, using header, body, and footer as such.
#header, body, footer: main list is all data, each inner list is a row, each list value is a collumn for that row
def buildTable(caption,header,body,footer):
            tableMultiline = f'''\n\t<table>
            <caption> <h1>{caption}</h1> </caption>
            <thead> _HEAD_
            </thead>
            <tbody> _BODY_
            </tbody>
            <tfoot> _FOOT_
            </tfoot>
        </table>\n'''
            multHead = ""
            multBody = ""
            multFoot = ""
            for item in header:
                multHead += "\n\t\t\t\t<tr>"
                for cell in item:
                    multHead += "<th>" + str(cell) + "</th>"
                multHead += "</tr>"
            for item in body:
                multBody += "\n\t\t\t\t<tr>"
                for cell in item:
                    multBody += "<td>" + str(cell) + "</td>"
                multBody += "</tr>"
            for item in footer:
                multFoot += "\n\t\t\t\t<tr>"
                for cell in item:
                    multFoot += "<td>" + str(cell) + "</td>"
                multFoot += "</tr>"
            tableMultiline = tableMultiline.replace("_HEAD_",multHead)
            tableMultiline = tableMultiline.replace("_BODY_",multBody)
            tableMultiline = tableMultiline.replace("_FOOT_",multFoot)
            return tableMultiline


def freqWords(data):
    for word in data:
        if word in types:
            types[word] += 1
        else:
            types[word] = 1
    return types

def processWordies(wordLists):
    newWordList = []
    for item in wordLists:
        newWordList.append(item.strip(" .,?!;:\n"))
    return newWordList

def tallyText(string):
    return freqWords(processWordies(string.split(" ")))


def buildImage(source, alt="Image"):
    return f'''<img src="{source}.png" alt="{alt}">'''


#buildCSSFull() -> string
def buildCSSFull():
    cssFull = ""
    cssFull += buildCSSBlock("body",["font-family","margin","padding","background","color","min-height"],["'Segoe UI', Tahoma, Geneva, Verdana, sans-serif","0","0","linear-gradient(135deg, #667eea 0%, #764ba2 100%)","#333","100vh"])
    cssFull += buildCSSBlock(".navbar nav",["background","backdrop-filter","box-shadow","position","top","z-index","padding","display","flex-wrap","align-items"],["rgba(255, 255, 255, 0.95)","blur(10px)","0 2px 10px rgba(0, 0, 0, 0.1)","sticky","0","1000","0.75rem 2rem","flex","wrap","center"])
    cssFull += buildCSSBlock(".navbar nav ol",["display","list-style","gap","margin","padding","align-items","flex-wrap"],["flex","none","1.5rem","0","0","center","wrap"])
    cssFull += buildCSSBlock(".navbar nav ol li",["display","position","margin","padding","height","width","font-size"],["inline-block","relative","0","0","auto","auto","1rem"])
    cssFull += buildCSSBlock(".navbar nav ol li a",["text-decoration","color","font-weight","transition","padding","display"],["none","#333","500","color 0.3s","0.5rem 0.75rem","block"])
    cssFull += buildCSSBlock(".navbar nav ol li a:hover",["color"],["#ff6b35"])
    cssFull += buildCSSBlock(".navbar nav ol li#navbarPagesDropdown",["cursor","padding","font-weight","color","border-radius"],["pointer","0.5rem 0.75rem","500","#333","5px"])
    cssFull += buildCSSBlock(".navbar nav ol li#navbarPagesDropdown:hover",["color"],["#ff6b35"])
    cssFull += buildCSSBlock(".navbar nav ol li ul",["display","position","top","left","background","min-width","box-shadow","border-radius","z-index","padding","margin","list-style","border","width"],["none","absolute","100%","0","white","200px","0 8px 30px rgba(0, 0, 0, 0.2)","10px","1001","0.5rem 0","0","none","none","auto"])
    cssFull += buildCSSBlock(".navbar nav ol li:hover > ul",["display","margin-top"],["block","0"])
    cssFull += buildCSSBlock(".navbar nav ol li ul li",["display","margin","padding","height","width","border-radius"],["block","0","0","auto","auto","0"])
    cssFull += buildCSSBlock(".navbar nav ol li ul li a.pagesLink",["color","padding","display","font-size","transition","text-decoration"],["#333","0.6rem 1.5rem","block","0.95rem","background 0.2s","none"])
    cssFull += buildCSSBlock(".navbar nav ol li ul li a.pagesLink:hover",["background","color"],["#f5f5f5","#ff6b35"])
    cssFull += buildCSSBlock("table",["width","border-collapse","margin","background","border-radius","overflow","box-shadow"],["100%","collapse","1rem 0","white","10px","hidden","0 4px 15px rgba(0, 0, 0, 0.1)"])
    cssFull += buildCSSBlock("table caption h1",["color","font-size","margin"],["#1a1a2e","1.5rem","1rem 0"])
    cssFull += buildCSSBlock("table th, table td",["border","padding","text-align"],["1px solid #e0e0e0","0.75rem","center"])
    cssFull += buildCSSBlock("table th",["background","color","font-weight"],["linear-gradient(135deg, #2e86ab, #ff6b35)","white","600"])
    cssFull += buildCSSBlock("table tr:nth-child(even)",["background"],["#f9f9f9"])
    cssFull += buildCSSBlock("table tr:hover",["background"],["#f0f0f0"])
    cssFull += buildCSSBlock("h1, h2, h3",["color","text-shadow"],["white","2px 2px 4px rgba(0, 0, 0, 0.3)"])
    cssFull += buildCSSBlock("h1",["font-size","text-align","margin"],["2.5rem","center","2rem 0"])
    cssFull += buildCSSBlock("h2",["font-size","margin"],["1.8rem","1.5rem 0"])
    cssFull += buildCSSBlock("p",["color","font-size","line-height","max-width","margin","padding"],["white","1.1rem","1.7","800px","1rem auto","0 1rem"])
    cssFull += buildCSSBlock("img",["max-width","height","display","margin"],["100%","auto","block","1rem auto"])
    cssFull += buildCSSBlock("a",["color","text-decoration","transition"],["#ffd166","none","color 0.3s"])
    cssFull += buildCSSBlock("a:hover",["color"],["#ff6b35"])
    return cssFull

#buildCSSBlock(cssElement,cssProperty,cssValue) -> string
#cssElement -> string
#cssProperty -> string
#cssValue -> string
#Creates a CSS block for element(s) cssElement, with respective properties and values.
#If inputs are invalid it will not render
def buildCSSBlock(cssElement,cssProperty,cssValue):
    cssMultiline = '''_ELEMENT_ {_PROPERTIES_
	}
	'''
    properties = ""
    cssMultiline = cssMultiline.replace("_ELEMENT_",cssElement)
    for i in range(len(cssProperty)):
        properties += "\n       " + cssProperty[i] + ": " + cssValue[i] + ";"
    cssMultiline = cssMultiline.replace("_PROPERTIES_",properties)
    return cssMultiline


def buildMeta(charset,description,keywords,author,viewport):
   return f'''\t<meta charset="{charset}">
    \t<meta name="description" content="{description}">
    \t<meta name="keywords" content="{keywords}">
    \t<meta name="author" content="{author}">
    \t<meta name="viewport" content="{viewport}">'''

def buildAllPokePara():
    return "<p>Pokemon is a very famous game that I've always enjoyed playing, although I'm not a hardcore player.</p>"

def buildHeadLinks(rel,type,href):
    return f'''\t<link rel="{rel}" type="{type}" href="{href}">'''

#makehead(title,css) -> string
#title -> string
#css -> list of lists, optimized for buildCSSBlock()
def titleCSS(title):
    return f'''\t<title> {title} </title>'''
#genPageHead() -> string
def genAllPokePageHead():
    allPokePageHead = ""
    #Example of how to add to pageHead
    allPokePageHead += ""
    #Example title and CSS commands (IMPORTANT)
    allPokePageHead += titleCSS("Pokemon")
    #Adding meta tags (IMPORTANT)
    allPokePageHead += indent + newLine + buildMeta("UTF-8","Pokemon Website","pokemon, class, data, python","Kemal Cater","width=device-width, initial-scale=1.0",)
    #Adding links (IMPORTANT)
    allPokePageHead += indent + newLine + buildHeadLinks("stylesheet","text/css","../PokeStyle.css")
    allPokePageHead += indent + newLine + buildHeadLinks("icon","image/x-icon","favicon.ico")
    return allPokePageHead

#genPageBody() -> string
def genAllPokePageBody():
    allPokePageBody = ""
    allPokePageBody += buildPokeNavBar()
    allPokePageBody += buildAllPokePara()
    allPokePageBody += buildTable("All Pokemon",[pokeData[0]],pokeData[1:],[])

    return allPokePageBody

def genPage(path,content):
    #giveFilePerms(path)
    f = open(path, "w", encoding="utf-8")
    f.write(content)
    f.close()




def buildTypeTable(pokeType):
    #bigTypesListForTable = []
    #for item in typesList:
    #    bigTypesListForTable.append([pokemon for pokemon in pokeDataSplit if f"{item}" in [type_.lower() for type_ in pokemon]])
    #print(bigTypesListForTable)
    #for i in range(len(typesList)):
    #    print(buildTable(f"{typesList[i]}",[pokeDataSplit[0]],[bigTypesListForTable[i]],[]))
    return [pokemon for pokemon in pokeData if pokeType in [type_.lower() for type_ in pokemon]]

def buildTypePage(pokeType):
    typeMultiline = '''
    <!DOCTYPE html>
    <html>
    <head>
        _HEAD_
    </head>
    <body>
        _BODY_
    </body>
    </html>'''
    typePageBody = ""
    typePageBody += buildPokeNavBar()
    typePageBody += buildTable(f"{pokeType.title()} Type Pokemon",[pokeData[0]],buildTypeTable(pokeType),[])
    typePageHead = ""
    typePageHead += titleCSS(f"{pokeType.title()} Type Pokemon")
    typePageHead += indent + newLine + buildMeta("UTF-8",f"Page for {pokeType} Type Pokemon",f"Pokemon, {pokeType}","Kemal Cater","width=device-width, initial-scale=1.0",)
    typePageHead += indent + newLine + buildHeadLinks("stylesheet","text/css","../PokeStyle.css")
    #typePageHead += indent + newLine + buildHeadLinks("icon","image/x-icon","favicon.ico")
    typeMultiline = typeMultiline.replace("_HEAD_",typePageHead)
    typeMultiline = typeMultiline.replace("_BODY_",typePageBody)
    return typeMultiline

def genTop10Page():
    top10PageMultiline = '''
    <!DOCTYPE html>
    <html>
    <head>
        _HEAD_
    </head>
    <body>
        _BODY_
    </body>
    </html>'''
    top10PageBody = ""
    top10PageBody += buildPokeNavBar()
    top10PageBody += buildTable("My Top 10 Favorite Pokemon",[['#', 'Front Image', 'Back Image', 'Name', 'Type 1', 'Type 2', 'Total', 'HP', 'Attack', 'Defense', 'Sp. Atk', 'Sp. Def', 'Speed', 'Generation', 'Legendary', 'Why I Like This Pokemon']],top10Rows,[])
    top10PageHead = ""
    top10PageHead +=  titleCSS("My Top 10 Favorite Pokemon")
    top10PageHead += indent + newLine + buildMeta("UTF-8",f"My favorite pokemon","Pokemon","Kemal Cater","width=device-width, initial-scale=1.0",)
    top10PageHead += indent + newLine + buildHeadLinks("stylesheet","text/css","../PokeStyle.css")
    top10PageMultiline = top10PageMultiline.replace("_HEAD_",top10PageHead)
    top10PageMultiline = top10PageMultiline.replace("_BODY_",top10PageBody)
    return top10PageMultiline

#Main Prog
with open("pokemon.csv", "r", encoding="utf-8") as pokeRawData:
    pokeRawData = pokeRawData.read()
    pokeDataSplit = pokeRawData.split("\n")
    pokeData = []
    for item in pokeDataSplit:
        pokeData.append(item.split(","))
    pokeData = pokeData[0:-1]
typesList = [row[i].lower() for row in pokeData[1:] for i in (4, 5) if row[i]]


for item in pokeData:
    typesStr += item[2] + " " + item[3] + " "

pokeData[0].insert(1,"Back Image")
pokeData[0].insert(1,"Front Image")
for row in pokeData[1:]:
    row.insert(1,buildImage(f"../img/back/{row[0]}"))
    row.insert(1,buildImage(f"../img/front/{row[0]}"))

pokeData[0][4] = buildLink("../pokemon","Type 1",True)
pokeData[0][5] = buildLink("../pokemon","Type 2",True)
'''for row in pokeData[1:]:
    row[4] = buildLink(ref=f"../pokemon/{row[4].lower()}.html",content=f"{row[4]}",newTab=True,styles="text-decoration: none; color: red;",id="tableTypes")
    row[5] = buildLink(f"../pokemon/{row[5].lower()}.html",f"{row[5]}",True,styles="text-decoration: none; color: red;",id="tableTypes")'''

pageMultiline.replace("_NAVBAR",buildPokeNavBar())


allPokePageMultiline = f'''
<!DOCTYPE html>
<html>
    <head> {genAllPokePageHead()}
    </head>
    <body>
    {genAllPokePageBody()}
    </body>
</html>
'''

namesList = ["Squirtle","Bulbasaur","Charizard","Beedrill","Rattata","Ninetales","Meowth","Graveler","Farfetch'd","Gyarados"]
top10Rows = [row for row in pokeData[1:] if len(row) > 0 and row[3].strip() in namesList]
reasons = ["I like Bulbasaur because it's just a<br>cute lil dude, chilling out<br>with that bulb on its back.",
           "Call me basic, but Charizard is on here<br>just because it's such an<br>iconic pokemon.",
           "Squirtle is on here just by virtue of<br>being so cute and cuddlable.",
           "I've always loved the character design<br>design of Beedrill, looking<br>so cool, girlbossing around",
           "Rattata is on this list, once again,<br>because it's an absolutely iconic<br>pokemon.",
           "I chose Ninetails because the East Asian<br>legends of different animal<br>spirits are so cool to learn about.",
           "Back when I played the card game, Meowth<br>was one of my first cards, and<br>thus deserved a spot here.",
           "Graveler is here because I still remember<br>how angry my sister used to get<br>fighting them.",
           "Farfetch'd literally just has an awesome<br>name, and it's so cute too.",
           "Once again, Gyarados played an important role<br>in my early plays of Pokemon,<br>and holds a place dear to me."]

for i in range(len(top10Rows)):
    top10Rows[i][0] = str(i + 1)
    top10Rows[i].append(reasons[i])

introPara = "My favorite pokemon ever is Inteleon, from Gen 8. I like Inteleon mostly just because it looks cool (by that I mean that it went on my hear me out cake)."

def genHomePage():
    makePokedexv1PageMultiline = '''
    <!DOCTYPE html>
    <html>
    <head>
        _HEAD_
    </head>
    <body>
        _BODY_
    </body>
    </html>'''
    makePokedexv1PageBody = ""
    makePokedexv1PageBody += buildHomeNavBar()
    makePokedexv1PageBody += "<h2>" + introPara + "</h2>"
    makePokedexv1PageBody += "<br>"
    makePokedexv1PageBody += '<img src="img/inteleon.png" alt="Inteleon" width="707" height="707">'
    for i in range(500):
        makePokedexv1PageBody += "\n<br>"
    makePokedexv1PageBody += "<h1>The minions have a message to the people of Ms. Alonso's class:</h1>"
    makePokedexv1PageBody += "<p>Haiiiiiiiiii</p><br>"
    makePokedexv1PageBody += '''<img src="../assets/hackinghaha.gif">'''
    makePokedexv1PageHead = ""
    makePokedexv1PageHead +=  titleCSS("Pokemon Home")
    makePokedexv1PageHead += indent + newLine + buildMeta("UTF-8",f"My home page","Pokemon","Kemal Cater","width=device-width, initial-scale=1.0",)
    makePokedexv1PageHead += indent + newLine + buildHeadLinks("stylesheet","text/css","PokeStyle.css")
    makePokedexv1PageMultiline = makePokedexv1PageMultiline.replace("_HEAD_",makePokedexv1PageHead)
    makePokedexv1PageMultiline = makePokedexv1PageMultiline.replace("_BODY_",makePokedexv1PageBody)
    return makePokedexv1PageMultiline
print(genHomePage())

#Write all other files next
for type in [row[i].lower() for row in pokeData[1:] for i in (4, 5) if row[i]]:
    genPage(f"pokemon/{type}.html",buildTypePage(type))

genPage("PokeStyle.css",buildCSSFull())
genPage("pokemon/allpokemon.html",allPokePageMultiline)
genPage("pokemon/top10.html",genTop10Page())
