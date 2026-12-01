
# TestCaseDetail


## Properties

Name | Type
------------ | -------------
`_case` | [TestCase](TestCase.md)
`custom_fields` | [Array&lt;CustomFieldValue&gt;](CustomFieldValue.md)
`generation` | [CaseGenerationSource](CaseGenerationSource.md)
`steps` | [Array&lt;TestStep&gt;](TestStep.md)
`tags` | [Array&lt;Tag&gt;](Tag.md)

## Example

```typescript
import type { TestCaseDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "_case": null,
  "custom_fields": null,
  "generation": null,
  "steps": null,
  "tags": null,
} satisfies TestCaseDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestCaseDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


