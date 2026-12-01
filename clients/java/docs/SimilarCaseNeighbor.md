

# SimilarCaseNeighbor


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**_case** | [**TestCase**](TestCase.md) |  |  |
|**duplicateWarning** | **Boolean** | True when score suggests a likely duplicate (≥ 0.85 or exact title match). |  |
|**fieldDiffs** | [**List&lt;CaseFieldDiff&gt;**](CaseFieldDiff.md) |  |  |
|**score** | **Double** | Combined FTS / trigram similarity in &#x60;[0, 1]&#x60; (higher &#x3D; closer). |  |



