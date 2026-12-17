#!/usr/bin/python3
print("Content-Type: text/html\n\n")

def buildCSSBlock(cssElement,cssProperty,cssValue):
    cssMultiline = '''_ELEMENT_ {
        _PROPERTIES_
	}
	'''
    properties = ""
    cssMultiline = cssMultiline.replace("_ELEMENT_",cssElement)
    for i in range(len(cssProperty)):
        properties += f"    " + cssProperty[i] + ":" + cssValue[i] + ";"
    cssMultiline = cssMultiline.replace("_PROPERTIES_",properties)
    return cssMultiline

def buildCSSFull():
    cssFull = ""
    cssFull += buildCSSBlock("table, th, td, tr",["border"],["1px solid"])
    cssFull += buildCSSBlock("table",["border-spacing"],["0px"])
    cssFull += buildCSSBlock("body",["background-color",],["yelow"])
    return cssFull

def makeAList(data):
    return [line.split(',') for line in data.split('\n') if line]
def studentAverage(scores):
    try:
        return round((int(scores[0]) + int(scores[1]) + int(scores[2])) / 3, 2)
    except (ValueError, IndexError):
        return 0

def makeTable(dataList, title):
    html = f"<h2>{title}</h2>\n<table class='sat-table'>\n"
    html += "<tr>" + "".join([f"<th>{cell}</th>" for cell in dataList[0]]) + "</tr>\n"
    for row in dataList[1:]:
        html += "<tr>" + "".join([f"<td>{cell}</td>" for cell in row]) + "</tr>\n"
    html += "</table>"
    return html
def cleanSATdata(dataList):
    cleaned = [row for row in dataList if 's' not in row[2:5]]
    cleaned = [row[1:] for row in cleaned]
    header = cleaned[0]
    header[1] = 'Test Takers'
    header[2] = 'Reading'
    header[3] = 'Math'
    header[4] = 'Writing'
    cleaned[0].append('Average')
    for row in cleaned[1:]:
        row.append(studentAverage(row[2:5]))
    return cleaned
def SAT_data(filename):
    with open(filename, 'r') as f:
        data = f.read()
    dataList = makeAList(data)
    if dataList[-1] == []:
        dataList = dataList[:-1]
    cleanedData = cleanSATdata(dataList)
    whole_SAT_table = makeTable(cleanedData, "All Schools")
    top_SAT_data = [cleanedData[0]] + [row for row in cleanedData[1:] if row[-1] >= 550]
    top_SAT_table = makeTable(top_SAT_data, "Top Scoring Schools")
    return f"""<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>SAT Scores</title>
    <link rel="stylesheet" href="style.css">
</head>
<body>
    <div id="navbar-placeholder"></div>
    <h1>SAT Scores of Schools</h1>
    <p>Below are the SAT score details for New York schools.</p>
    {top_SAT_table}
    {whole_SAT_table}
    <script src="app.js"></script>
</body>
</html>"""

print(SAT_data("2012_SAT_Results.csv"))
